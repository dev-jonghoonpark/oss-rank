//! GitHub 프로필 location 문자열 → ISO 3166-1 국가 코드.
//!
//! 국가명·주요 도시·주(州) 이름으로 판별한다. 여러 개가 걸리면 문자열에서 가장 뒤에 끝나는 것을 고른다
//! ("Paris, Texas" → 미국, "Seoul, Korea" → 한국). 끝 위치가 같으면 더 긴 것을 고른다
//! ("New South Wales" → 호주, "Wales"가 아니라).

use regex::Regex;
use std::sync::LazyLock;

/// 판별하지 못했을 때.
pub const UNKNOWN: &str = "UNKNOWN";

/// 국가 이름 (코드:한국어:영어). 화면(app.js)도 ranking.json으로 같은 목록을 받는다.
const NAMES: &str = include_str!("../web/countries.txt");

/// 코드 → (한국어, 영어)
pub fn names() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    NAMES.lines().filter_map(|l| {
        let mut it = l.splitn(3, ':');
        Some((it.next()?, it.next()?, it.next()?))
    })
}

pub fn name(code: &str, lang: &str) -> Option<&'static str> {
    names().find(|(c, _, _)| *c == code).map(|(_, ko, en)| if lang == "ko" { ko } else { en })
}

/// "Cambridge, MA"처럼 끝에 붙은 미국 주·캐나다 주 약어.
const US_STATES: &[&str] = &[
    "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "DC", "FL", "GA", "HI", "ID", "IL", "IN", "IA", "KS", "KY", "LA", "ME",
    "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH", "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI",
    "SC", "SD", "TN", "TX", "UT", "VT", "VA", "WA", "WV", "WI", "WY",
];
const CA_PROVINCES: &[&str] = &["ON", "BC", "QC", "AB", "MB", "NS", "NB", "NL", "PE"];

static STATE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s*([A-Z]{2})\s*$").unwrap());

/// 국기 이모지(🇧🇪 = 지역 표시 문자 B + E)를 국가 코드로 바꾼다.
fn flag_code(loc: &str) -> Option<(String, usize)> {
    let chars: Vec<(usize, char)> = loc.char_indices().collect();
    let ri = |c: char| (0x1F1E6..=0x1F1FF).contains(&(c as u32));
    let mut found = None;
    for w in chars.windows(2) {
        let ((_, a), (j, b)) = (w[0], w[1]);
        if ri(a) && ri(b) {
            let code: String = [a, b].iter().map(|c| (b'A' + (*c as u32 - 0x1F1E6) as u8) as char).collect();
            found = Some((code, j + b.len_utf8()));
        }
    }
    found
}

fn leak(code: String) -> &'static str {
    // 국가 코드는 많아야 수백 개라 정적 문자열로 만들어 둔다.
    static CACHE: LazyLock<std::sync::Mutex<std::collections::HashMap<String, &'static str>>> =
        LazyLock::new(Default::default);
    let mut m = CACHE.lock().unwrap();
    *m.entry(code.clone()).or_insert_with(|| Box::leak(code.into_boxed_str()))
}

/// (국가 코드, 패턴). ASCII 패턴은 단어 경계로, 그 밖의 문자(한글·한자 등)는 부분 문자열로 찾는다.
/// 다른 나라 지명과 겹치는 이름(Cambridge, Georgia 등)은 넣지 않는다.
const TABLE: &[(&str, &[&str])] = &[
    ("KR", &["korea", "south korea", "republic of korea", "대한민국", "한국", "🇰🇷", "seoul", "서울", "busan", "pusan", "부산", "incheon", "인천", "daegu", "대구", "daejeon", "대전", "gwangju", "광주", "ulsan", "울산", "suwon", "수원", "seongnam", "성남", "pangyo", "판교", "bundang", "분당", "yongin", "용인", "gyeonggi", "경기", "goyang", "고양", "ilsan", "일산", "anyang", "안양", "hwaseong", "jeju", "제주", "sejong", "세종", "gangnam", "강남", "cheongju", "청주", "jeonju", "전주", "changwon", "창원", "pohang", "포항", "icheon", "이천", "gimpo", "김포", "bucheon", "부천", "uijeongbu", "pyeongtaek", "cheonan", "천안", "gumi", "구미", "wonju", "원주", "chuncheon", "춘천"]),
    ("KP", &["north korea", "pyongyang"]),
    ("US", &["united states", "usa", "u.s.a", "u.s.", "us", "america", "🇺🇸", "san francisco", "sf", "bay area", "silicon valley", "new york", "nyc", "brooklyn", "seattle", "redmond", "bellevue", "california", "los angeles", "san diego", "san jose", "mountain view", "palo alto", "sunnyvale", "menlo park", "cupertino", "santa clara", "oakland", "berkeley", "texas", "austin", "dallas", "houston", "washington", "boston", "massachusetts", "chicago", "illinois", "portland", "oregon", "denver", "colorado", "boulder", "atlanta", "new jersey", "virginia", "north carolina", "raleigh", "pittsburgh", "philadelphia", "pennsylvania", "florida", "miami", "michigan", "ohio", "minnesota", "utah", "arizona", "phoenix", "maryland", "connecticut", "wisconsin", "tennessee", "nashville", "missouri"]),
    ("CN", &["china", "prc", "中国", "中國", "beijing", "北京", "shanghai", "上海", "shenzhen", "深圳", "hangzhou", "杭州", "guangzhou", "广州", "chengdu", "成都", "nanjing", "南京", "wuhan", "武汉", "xi'an", "xian", "西安", "suzhou", "苏州", "hefei", "合肥", "tianjin", "天津", "chongqing", "重庆", "xiamen", "厦门", "changsha", "长沙", "dalian", "大连", "jinan", "qingdao", "zhengzhou"]),
    ("JP", &["japan", "日本", "tokyo", "東京", "osaka", "大阪", "kyoto", "京都", "yokohama", "横浜", "fukuoka", "福岡", "nagoya", "名古屋", "sapporo", "札幌", "kobe", "sendai"]),
    ("TW", &["taiwan", "台灣", "台湾", "taipei", "台北", "hsinchu", "新竹", "taichung", "台中", "kaohsiung", "高雄", "tainan"]),
    ("HK", &["hong kong", "hongkong", "香港"]),
    ("SG", &["singapore", "sg", "新加坡"]),
    ("IN", &["india", "bharat", "bangalore", "bengaluru", "mumbai", "bombay", "delhi", "new delhi", "hyderabad", "pune", "chennai", "kolkata", "noida", "gurgaon", "gurugram", "ahmedabad", "kerala", "jaipur", "indore", "coimbatore", "chandigarh", "karnataka", "maharashtra", "tamil nadu", "telangana", "banglore", "haryana", "punjab, india", "gujarat", "rajasthan", "uttar pradesh", "andhra pradesh", "west bengal", "odisha", "vijayawada", "vellore", "tiruppur", "dharwad", "ambala", "lucknow", "nagpur", "bhopal", "visakhapatnam", "thiruvananthapuram", "mysore", "mysuru", "surat", "vadodara"]),
    ("DE", &["germany", "deutschland", "berlin", "munich", "münchen", "muenchen", "hamburg", "frankfurt", "cologne", "köln", "koeln", "stuttgart", "düsseldorf", "dusseldorf", "karlsruhe", "dresden", "leipzig", "nuremberg", "nürnberg", "hannover", "bonn", "heidelberg", "darmstadt", "bavaria", "bayern"]),
    ("GB", &["united kingdom", "uk", "u.k.", "great britain", "england", "scotland", "wales", "london", "manchester", "edinburgh", "oxford", "bristol", "glasgow", "leeds", "liverpool", "sheffield", "nottingham", "brighton", "belfast"]),
    ("FR", &["france", "paris", "lyon", "toulouse", "nantes", "grenoble", "bordeaux", "marseille", "lille", "montpellier", "rennes", "strasbourg"]),
    ("NL", &["netherlands", "the netherlands", "nederland", "holland", "amsterdam", "rotterdam", "utrecht", "eindhoven", "the hague", "den haag", "delft", "leiden", "groningen"]),
    ("CA", &["canada", "toronto", "vancouver", "montreal", "montréal", "ottawa", "waterloo", "calgary", "edmonton", "quebec", "québec", "ontario", "british columbia", "winnipeg", "halifax"]),
    ("AU", &["australia", "sydney", "melbourne", "brisbane", "canberra", "adelaide", "new south wales", "nsw", "victoria, australia", "queensland"]),
    ("NZ", &["new zealand", "auckland", "wellington", "christchurch"]),
    ("BR", &["brazil", "brasil", "são paulo", "sao paulo", "rio de janeiro", "belo horizonte", "porto alegre", "curitiba", "florianópolis", "florianopolis", "recife", "brasília", "brasilia", "campinas", "fortaleza"]),
    ("RU", &["russia", "russian federation", "россия", "moscow", "москва", "saint petersburg", "st. petersburg", "st petersburg", "санкт-петербург", "novosibirsk", "kazan", "yekaterinburg"]),
    ("UA", &["ukraine", "україна", "украина", "kyiv", "kiev", "київ", "lviv", "kharkiv", "odesa", "odessa", "dnipro"]),
    ("PL", &["poland", "polska", "warsaw", "warszawa", "kraków", "krakow", "wrocław", "wroclaw", "gdańsk", "gdansk", "poznań", "poznan", "łódź", "lodz"]),
    ("ES", &["spain", "españa", "espana", "madrid", "barcelona", "valencia", "sevilla", "seville", "bilbao", "málaga", "malaga", "zaragoza"]),
    ("IT", &["italy", "italia", "rome", "roma", "milan", "milano", "turin", "torino", "bologna", "florence", "firenze", "naples", "napoli", "pisa", "padova", "padua"]),
    ("PT", &["portugal", "lisbon", "lisboa", "porto", "braga", "coimbra"]),
    ("SE", &["sweden", "sverige", "stockholm", "gothenburg", "göteborg", "malmö", "malmo", "uppsala", "lund"]),
    ("NO", &["norway", "norge", "oslo", "bergen", "trondheim"]),
    ("DK", &["denmark", "danmark", "copenhagen", "københavn", "aarhus"]),
    ("FI", &["finland", "suomi", "helsinki", "tampere", "espoo", "oulu", "turku"]),
    ("CH", &["switzerland", "schweiz", "suisse", "svizzera", "zurich", "zürich", "geneva", "genève", "geneve", "bern", "lausanne", "basel"]),
    ("AT", &["austria", "österreich", "osterreich", "vienna", "wien", "graz", "linz", "innsbruck", "salzburg"]),
    ("BE", &["belgium", "belguim", "belgique", "belgië", "brussels", "bruxelles", "antwerp", "ghent", "gent", "leuven", "liège"]),
    ("IE", &["ireland", "dublin", "cork", "galway", "limerick"]),
    ("CZ", &["czech republic", "czechia", "czech", "prague", "praha", "brno", "ostrava"]),
    ("SK", &["slovakia", "bratislava", "košice", "kosice"]),
    ("HU", &["hungary", "magyarország", "budapest", "debrecen", "szeged"]),
    ("RO", &["romania", "românia", "bucharest", "bucurești", "cluj", "cluj-napoca", "iasi", "iași", "timisoara", "timișoara"]),
    ("BG", &["bulgaria", "sofia", "plovdiv", "varna"]),
    ("GR", &["greece", "athens", "thessaloniki"]),
    ("RS", &["serbia", "belgrade", "beograd", "novi sad"]),
    ("HR", &["croatia", "hrvatska", "zagreb"]),
    ("SI", &["slovenia", "ljubljana"]),
    ("BY", &["belarus", "minsk"]),
    ("LT", &["lithuania", "vilnius", "kaunas"]),
    ("LV", &["latvia", "riga"]),
    ("EE", &["estonia", "tallinn", "tartu"]),
    ("TR", &["turkey", "türkiye", "turkiye", "istanbul", "i̇stanbul", "ankara", "izmir", "i̇zmir"]),
    ("IL", &["israel", "tlv", "tel aviv", "tel-aviv", "jerusalem", "haifa", "herzliya"]),
    ("AE", &["uae", "united arab emirates", "dubai", "abu dhabi"]),
    ("SA", &["saudi arabia", "riyadh", "jeddah"]),
    ("IR", &["iran", "tehran", "isfahan", "shiraz"]),
    ("EG", &["egypt", "cairo", "alexandria"]),
    ("NG", &["nigeria", "lagos", "abuja"]),
    ("KE", &["kenya", "nairobi"]),
    ("ZA", &["south africa", "cape town", "johannesburg", "pretoria", "durban"]),
    ("MA", &["morocco", "casablanca", "rabat"]),
    ("PK", &["pakistan", "lahore", "karachi", "islamabad", "rawalpindi"]),
    ("BD", &["bangladesh", "dhaka"]),
    ("LK", &["sri lanka", "colombo"]),
    ("NP", &["nepal", "kathmandu"]),
    ("VN", &["vietnam", "viet nam", "việt nam", "hanoi", "ha noi", "hà nội", "ho chi minh", "hồ chí minh", "saigon", "da nang", "đà nẵng"]),
    ("TH", &["thailand", "bangkok", "chiang mai"]),
    ("MY", &["malaysia", "kuala lumpur", "penang", "selangor"]),
    ("ID", &["indonesia", "jakarta", "bandung", "yogyakarta", "surabaya", "bali"]),
    ("PH", &["philippines", "manila", "cebu", "quezon city"]),
    ("MX", &["mexico", "méxico", "cdmx", "guadalajara", "monterrey"]),
    ("AR", &["argentina", "buenos aires", "rosario", "mendoza"]),
    ("CO", &["colombia", "bogotá", "bogota", "medellín", "medellin"]),
    ("CL", &["chile", "santiago"]),
    ("PE", &["peru", "perú", "lima"]),
    ("UY", &["uruguay", "montevideo"]),
    ("VE", &["venezuela", "caracas"]),
    ("EC", &["ecuador", "quito"]),
    ("CY", &["cyprus", "nicosia", "limassol"]),
    ("DZ", &["algeria", "algiers"]),
    ("TN", &["tunisia", "tunis", "sfax"]),
    ("KZ", &["kazakhstan", "kazahstan", "almaty", "astana"]),
    ("UZ", &["uzbekistan", "tashkent"]),
    ("AM", &["armenia", "yerevan"]),
    ("AZ", &["azerbaijan", "baku"]),
    ("MD", &["moldova", "chisinau", "chișinău"]),
    ("ZW", &["zimbabwe", "harare"]),
    ("GH", &["ghana", "accra"]),
    ("ET", &["ethiopia", "addis ababa"]),
    ("UG", &["uganda", "kampala"]),
    ("MG", &["madagascar", "antananarivo", "fianarantsoa"]),
    ("PS", &["palestine", "gaza", "ramallah"]),
    ("YE", &["yemen", "sana'a", "sana`a", "sanaa"]),
    ("JO", &["jordan", "amman"]),
    ("LB", &["lebanon", "beirut"]),
    ("QA", &["qatar", "doha"]),
    ("IS", &["iceland", "reykjavik", "reykjavík"]),
    ("LU", &["luxembourg"]),
    ("MT", &["malta", "valletta"]),
];

struct Matcher {
    code: &'static str,
    re: Regex,
}

static MATCHERS: LazyLock<Vec<Matcher>> = LazyLock::new(|| {
    TABLE
        .iter()
        .map(|(code, pats)| {
            let alts: Vec<String> = pats
                .iter()
                .map(|p| {
                    let q = regex::escape(p);
                    // 영문 지명은 단어 경계로 찾아 "Indiana"가 India로, "Koreatown"이 한국으로 잡히지 않게 한다.
                    // 한글·한자 지명은 "서울특별시"처럼 붙어 쓰이므로 부분 문자열로 찾는다.
                    let first_alnum = p.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
                    let last_alnum = p.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
                    match (first_alnum, last_alnum) {
                        (true, true) => format!(r"\b{q}\b"),
                        (true, false) => format!(r"\b{q}"),
                        (false, true) => format!(r"{q}\b"),
                        (false, false) => q,
                    }
                })
                .collect();
            Matcher { code, re: Regex::new(&format!("(?i)(?:{})", alts.join("|"))).unwrap() }
        })
        .collect()
});

/// location 문자열로 국가 코드를 판별한다. 판별하지 못하면 `UNKNOWN`.
pub fn detect(location: Option<&str>) -> &'static str {
    let Some(loc) = location.map(str::trim).filter(|l| !l.is_empty()) else {
        return UNKNOWN;
    };
    let mut best: Option<(&'static str, usize, usize)> = None; // (코드, 끝 위치, 길이)
    for m in MATCHERS.iter() {
        for hit in m.re.find_iter(loc) {
            let cand = (m.code, hit.end(), hit.len());
            best = match best {
                Some(b) if (b.1, b.2) >= (cand.1, cand.2) => Some(b),
                _ => Some(cand),
            };
        }
    }
    if let Some((code, end)) = flag_code(loc) {
        let cand = (leak(code), end, 2);
        if best.is_none_or(|b| cand.1 >= b.1) {
            best = Some(cand);
        }
    }
    if best.is_none() {
        if let Some(abbr) = STATE_SUFFIX.captures(loc).map(|c| c.get(1).unwrap().as_str()) {
            if US_STATES.contains(&abbr) {
                return "US";
            }
            if CA_PROVINCES.contains(&abbr) {
                return "CA";
            }
        }
    }
    best.map_or(UNKNOWN, |b| b.0)
}

#[cfg(test)]
mod tests {
    use super::{detect, name, TABLE};

    #[test]
    fn korea() {
        for loc in ["Seoul, Korea", "서울특별시", "Republic of Korea", "Pangyo", "Busan, South Korea", "🇰🇷", "경기도 성남시"] {
            assert_eq!(detect(Some(loc)), "KR", "{loc}");
        }
    }

    #[test]
    fn other_countries() {
        let cases = [
            ("San Francisco, CA", "US"),
            ("Berlin, Germany", "DE"),
            ("Tokyo", "JP"),
            ("北京", "CN"),
            ("Bengaluru, India", "IN"),
            ("London, UK", "GB"),
            ("Sydney, New South Wales, Australia", "AU"),
            ("New South Wales", "AU"),
            ("Paris, Texas", "US"),
            ("Toronto, ON", "CA"),
            ("São Paulo, Brasil", "BR"),
            ("North Korea", "KP"),
            ("Zürich", "CH"),
            ("Cambridge, MA", "US"),
            ("Richmond, VA", "US"),
            ("Kingston, ON", "CA"),
            ("Brussel 🇧🇪", "BE"),
            ("🇫🇷", "FR"),
            ("이천", "KR"),
        ];
        for (loc, want) in cases {
            assert_eq!(detect(Some(loc)), want, "{loc}");
        }
    }

    #[test]
    fn every_detectable_country_has_a_name() {
        for (code, _) in TABLE {
            assert!(name(code, "en").is_some() && name(code, "ko").is_some(), "countries.txt에 {code}가 없습니다");
        }
    }

    #[test]
    fn unknown() {
        assert_eq!(detect(Some("Indiana Jones fan club")), "UNKNOWN"); // Indiana는 India가 아님
        assert_eq!(detect(Some("Koreatown")), "UNKNOWN");
        assert_eq!(detect(Some("Earth")), "UNKNOWN");
        assert_eq!(detect(Some("  ")), "UNKNOWN");
        assert_eq!(detect(None), "UNKNOWN");
    }
}
