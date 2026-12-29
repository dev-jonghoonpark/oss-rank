//! SQLite 저장소. 수집 결과와 사용자 캐시를 담는다.

use anyhow::Result;
use rusqlite::Connection;
use std::path::Path;

pub fn open(path: &Path) -> Result<Connection> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS repos (
            name            TEXT PRIMARY KEY,   -- owner/name
            category        TEXT NOT NULL,
            mode            TEXT NOT NULL,      -- pr | commit
            owner_type      TEXT,               -- User | Organization
            default_branch  TEXT,
            last_synced_at  TEXT                -- RFC3339, 마지막 수집 시작 시각
        );

        -- 반영된 기여 1건 = 1행. PR이면 ext_id = PR 번호, 커밋이면 sha.
        CREATE TABLE IF NOT EXISTS contributions (
            repo          TEXT NOT NULL REFERENCES repos(name),
            kind          TEXT NOT NULL,        -- pr | commit
            ext_id        TEXT NOT NULL,
            url           TEXT NOT NULL,
            title         TEXT NOT NULL,
            author_login  TEXT,                 -- GitHub 계정과 연결되면 login
            author_name   TEXT,
            author_email  TEXT,                 -- 커밋 방식만. 화면에는 내보내지 않는다.
            author_type   TEXT,                 -- User | Bot | ...
            association   TEXT,                 -- PR의 authorAssociation
            merged_by     TEXT,
            approved_by_other INTEGER,          -- 작성자 말고 다른 사람의 승인 리뷰가 있었나 (PR만)
            merged_at     TEXT NOT NULL,        -- 반영 시각 (PR 머지 / 커밋 committedDate)
            PRIMARY KEY (repo, ext_id)
        );
        CREATE INDEX IF NOT EXISTS idx_contrib_login ON contributions(author_login);
        CREATE INDEX IF NOT EXISTS idx_contrib_email ON contributions(author_email);
        CREATE INDEX IF NOT EXISTS idx_contrib_email_time ON contributions(author_email, merged_at);

        CREATE TABLE IF NOT EXISTS users (
            login       TEXT PRIMARY KEY,
            name        TEXT,
            location    TEXT,
            avatar_url  TEXT,
            fetched_at  TEXT NOT NULL
        );

        -- GitHub 연동 여부를 마지막으로 확인한 시각 (login 없는 커밋 이메일).
        CREATE TABLE IF NOT EXISTS email_checks (
            email       TEXT PRIMARY KEY,
            checked_at  TEXT NOT NULL
        );

        -- 레포 설명·주 언어·토픽. 분야 분류와 화면 표시에 쓴다.
        CREATE TABLE IF NOT EXISTS repo_meta (
            name         TEXT PRIMARY KEY,
            description  TEXT,
            language     TEXT,
            topics       TEXT,              -- JSON 배열
            stars        INTEGER,
            fetched_at   TEXT NOT NULL
        );
        "#,
    )?;
    // 이전 스키마에서 만든 DB에 새 컬럼을 추가한다.
    let has_col: bool = conn
        .prepare("SELECT 1 FROM pragma_table_info('contributions') WHERE name = 'approved_by_other'")?
        .exists([])?;
    if !has_col {
        conn.execute("ALTER TABLE contributions ADD COLUMN approved_by_other INTEGER", [])?;
    }
    // repos.yml에서 빠진 레포는 기록을 지우지 않고 집계에서만 뺀다.
    let has_active: bool = conn
        .prepare("SELECT 1 FROM pragma_table_info('repos') WHERE name = 'active'")?
        .exists([])?;
    if !has_active {
        conn.execute("ALTER TABLE repos ADD COLUMN active INTEGER NOT NULL DEFAULT 1", [])?;
    }
    // 시간 제한에 걸려 멈춘 수집을 다음 실행에서 이어 받기 위한 자리 (Chromium처럼 큰 레포의 첫 수집)
    let has_resume: bool = conn
        .prepare("SELECT 1 FROM pragma_table_info('repos') WHERE name = 'resume_cursor'")?
        .exists([])?;
    if !has_resume {
        conn.execute_batch(
            "ALTER TABLE repos ADD COLUMN resume_cursor TEXT;
             ALTER TABLE repos ADD COLUMN resume_cutoff TEXT;
             ALTER TABLE repos ADD COLUMN resume_started TEXT;",
        )?;
    }
    Ok(conn)
}
