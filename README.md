**English** · [한국어](README.ko.md)

# oss-rank

A ranking of developers by **accepted contributions** to a curated set of open source repositories. You can view it by country.

Site: https://dev-jonghoonpark.github.io/oss-rank/

Commits to your own repositories and private activity don't count. Only contributions that maintainers reviewed and accepted do.

## Counting rules

| Mode | One contribution | Used for |
|---|---|---|
| `pr` | A PR merged into the default branch | Repositories that merge with GitHub's merge button |
| `commit` | A commit on the default branch (merge commits excluded) | Repositories that land changes from the command line and only close the PR (Spring, Spark, Node, Kotlin, etc.), and mailing list or Gerrit projects (linux, git, postgres, go, chromium) |

- If `repos.yml` doesn't set `mode`, it is chosen on the first collection. If at least 50% of closed PRs were merged, the mode is `pr`; otherwise it's `commit`.
- For a repository with `merged_label`, a closed PR carrying that label counts as merged. OpenJDK uses `integrated`, PyTorch uses `Merged`.
- PRs merged by their own author (self-merges) count. Only people with write access can merge on GitHub, so a self-merge is a contribution landed by a maintainer.
- These don't count:
  - Bots: GitHub App bots, accounts whose names end in `[bot]`, `-bot` or `-robot` or start with `bot-`, commits by Google Cloud service accounts (`*.gserviceaccount.com`, such as Chromium's autorollers), and a list of automation accounts that are regular user accounts
  - Contributions by the owner of a personal repository to that repository
  - PRs merged into a branch other than the default branch (backports, etc.)
- Organization entries (`orgs`) include only repositories above a star threshold. Archived repositories, sample or tutorial repositories, and mirrors with no PRs at all (kubernetes/client-go, etc.) are left out.
- Repositories removed from `repos.yml` keep their history in the database but are excluded from aggregation.

## Identifying contributors

- One contributor is one GitHub account. When a commit email is verified on a GitHub account, GitHub links the commit to that account, so it counts toward that account.
- An email that isn't linked to any account counts as its own contributor.
  - Its country is `UNKNOWN`.
  - The site shows only the commit author name and a link to the latest commit. The email is never published.
- To link, add the commit email to your GitHub account (Settings → Emails) and verify it. It can stay private. Unlinked emails are rechecked weekly, and once linked, all past contributions from that email move to the account.
- Country comes from the location on the GitHub profile (`src/country.rs`). It recognizes about 90 countries by country name, major cities, US and Canadian state abbreviations ("Cambridge, MA") and flag emoji, and falls back to `UNKNOWN`. In the 2026-12-20 data, 93% of users with a location were matched. On request, `users.yml` sets a country directly or removes someone from the ranking.

## Running it

```sh
# Token: the GITHUB_TOKEN environment variable, or `gh auth token` if that's unset.
cargo build --release

# Collect only some repositories (names expanded from orgs work too)
./target/release/oss-rank collect --repo apache/kafka --repo openjdk/jdk

# Everything: collect → check email links → refresh profiles → refresh repo metadata → build the site
./target/release/oss-rank run --out site --budget-minutes 240

# Look at the result
python3 -m http.server -d site 8000
```

| Command | What it does |
|---|---|
| `collect` | Incremental collection. A repository collected for the first time is backfilled from `defaults.backfill_since`. `--since` sets a start date to re-collect from; `--max-pages` caps pages per repository (for testing). |
| `relink` | Checks whether commit emails without a login have since been linked to a GitHub account. |
| `profiles` | Caches contributors' names, locations and avatars (refreshed every 7 days). |
| `meta` | Refreshes repository descriptions, primary languages and topics (every 7 days). |
| `targets` | Prints the repositories to collect, with `repos.yml` organization entries expanded. |
| `build` | Aggregates and writes `index.html` and `data/*.json` into `site/`. |
| `run` | Runs the steps above in order. When `--budget-minutes` runs out, it stops between pages, saves its position, and the next run continues from there, so even a first backfill of a very large repository (Chromium) spans several runs. |

Collection state lives in `state/oss-rank.db` (SQLite). Each profile keeps up to the latest 500 contributions.

## Fields and ecosystems (`fields.yml`)

- Fields have two levels: 12 top-level fields with about 50 subfields under them. Each repository belongs to one or two subfields, written as `field/subfield` (for example `data/stream`).
- A repository's subfields come from `repos` first, then `owner_defaults`, then a guess from GitHub topics. If none apply, it is `other/unclassified`.
- The ecosystem (Apache Software Foundation, CNCF, company-led, etc.) is set by the repository owner.
- The primary language is taken from GitHub as is.
- Names and descriptions are written per language code (`ko`, `en`). Quote any value that contains a comma. `cargo test` fails if a value is cut off or a language is missing. `keywords` are search terms for the site and match regardless of language.

## Site languages

All UI text is in the `I18N` dictionary in `web/index.html`, one entry per language. To add a language:

1. Add `{ code, label, locale }` to `LANGS`.
2. Add a dictionary with the same keys to `I18N`. Missing keys fall back to English, then Korean.
3. Add the language code to the field and ecosystem names and descriptions in `fields.yml`, and to `LANGS` in `src/config.rs`. Add country names to `web/countries.txt`.

## README widget

Widgets for GitHub profile READMEs are drawn by a small Vercel function (`vercel/`) from the options in the URL. Anyone linked to a GitHub account can use them.

```
<WIDGET_URL>/card.svg?u=<login>&theme=light|dark&lang=en|ko&repos=owner/name,…&n=0-3&period=all|12m
<WIDGET_URL>/badge.svg?u=<login>&lang=en|ko&period=12m|all
```

| Option | Meaning |
|---|---|
| `repos` | Repositories to show, in this order (up to 3). Full names or the part after the owner both work. |
| `n` | How many to show (0–3). Without `repos`, the top `n` by contributions are shown. `0` hides the repository column. |
| `period` | Count contributions over all time (`all`, card default) or the last 12 months (`12m`, badge default). |

- The build writes one small JSON per person (`data/w/<login>.json`) and the function reads it from the site. Responses are cached for an hour.
- The **README widget** page (`widget/`) lets you pick a style, theme (auto, light, dark), language, period and repositories (automatic by count, or pick and order them yourself), shows a preview drawn with the same renderer, and gives you the code to paste. "Auto" uses `<picture>` with `prefers-color-scheme`.
- Deploying: import this repository in Vercel with **Root Directory `vercel`** and Framework **Other**. Put the deployment URL in the `WIDGET_URL` repository variable. `DATA_BASE` (Vercel environment variable, optional) overrides where the data is read from.
- Tests: `deno test --allow-env vercel/test/`

## Search engines and analytics

- Every page has a real URL (`u/<login>/`, `r/<owner>/<name>/`, `repos/`, `join/`, `widget/`) and is pre-rendered as HTML with its own title, description, canonical URL, Open Graph tags and JSON-LD. The app then takes over in the browser. Paths without a pre-rendered page (for example contributors without a GitHub account) are served by `404.html`, which runs the same app and is marked `noindex`.
- `sitemap.xml` lists the pre-rendered pages. Submit `<site>/sitemap.xml` in Google Search Console.
- Old `#/...` links redirect to the new URLs.
- Set these as repository **variables** (Settings → Secrets and variables → Actions → Variables). Empty values leave the tags out.

| Variable | What it does |
|---|---|
| `GA_MEASUREMENT_ID` | Google Analytics 4 measurement ID (`G-…`). Sends `page_view` on every screen change, plus `filter_apply`, `language_change` and `widget_copy` events. |
| `WIDGET_URL` | URL of the widget deployment on Vercel (for example `https://oss-rank-widget.vercel.app`). |
| `GOOGLE_SITE_VERIFICATION` | The `content` value of Search Console's HTML tag verification. |
| `SITE_URL` (env, optional) | Site URL used in canonical links and the sitemap. Defaults to `https://<owner>.github.io/<repo>/`. |

## Deployment (GitHub Actions)

`.github/workflows/daily.yml` runs daily at 03:17 KST.

1. Downloads the collection state (`oss-rank.db.zst.enc`) from the GitHub Release `state` and restores it (`scripts/state.sh restore`).
2. Runs the tests, then `run`.
3. Compresses and encrypts the state again and overwrites it in the same Release (`scripts/state.sh save`).
4. Deploys `site/` to GitHub Pages.

The collection state contains commit author emails. Only the encrypted file goes into the public repository, and the key lives in the `STATE_KEY` repository secret. To use the same state locally, run `STATE_KEY=... scripts/state.sh restore`.

Setup before the first deployment:

- Settings → Pages → Source: **GitHub Actions**.
- Settings → Secrets: add `STATE_KEY` (the state encryption key, any long random string).
- (Optional) Settings → Secrets: add `RANK_GITHUB_TOKEN`, a fine-grained token with read access to public repositories. Without it the default `GITHUB_TOKEN` is used. Its GraphQL limit is 1,000 points per hour, which is enough for daily incremental runs, but adding many repositories at once spreads the backfill over several days.

## Getting a repository listed

The **Get listed** tab on the site (`#/join`) has the same information.

### Requesting a repository

1. Check that it meets all the criteria below.
2. Fill in the [repository request form](../../issues/new?template=repo-request.yml) with the repository (owner/name), its field and why it should be listed.
3. A maintainer checks the criteria and adds it to `repos.yml` and `fields.yml`.
4. It shows up in the next morning's update. A newly added repository is backfilled from `backfill_since`.

**Criteria**

- Uses an OSI-approved license.
- Has accepted contributions in the last 6 months.
- Had at least 20 distinct outside contributors in the last 12 months.
- Accepts changes through public review (GitHub PRs or a mailing list).
- Is not a tutorial, sample, awesome-list or translation-only repository.

### Adding a repository (maintainers)

Add one line to `repos` in `repos.yml`, and its subfields to `repos` in `fields.yml`, then merge into main.

```yaml
# repos.yml
  - { repo: owner/name }

# fields.yml
  owner/name: [data/stream]
```

- You usually don't set `mode`; it is decided on the first collection.
- For a repository that marks accepted PRs with a label instead of the merge button, set `merged_label`.
- After adding it to `repos.yml`, you can check which mode it gets with:

```sh
./target/release/oss-rank collect --repo owner/name --max-pages 1
```

### If your record looks wrong

- **Your commits aren't linked to you:** add the email you used in your commits to your [GitHub email settings](https://github.com/settings/emails) and verify it. It can stay private. Within a week, all past contributions from that email are merged into your account.
- **You want to set your country or opt out:** fill in the [country or opt-out request form](../../issues/new?template=user-request.yml). Only requests for the account that opens the issue are processed, and a maintainer applies them in `users.yml`.
