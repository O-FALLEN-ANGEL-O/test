//! Pulls links, phone numbers, UPI IDs and emails out of a message and checks each one.

use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Note {
    pub level: &'static str, // "bad" | "warn" | "ok"
    pub text: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Indicator {
    pub kind: &'static str, // "link" | "phone" | "upi" | "email"
    pub value: String,
    /// Normalised form used for the crowd list (hashed on the device before it is sent).
    pub key: String,
    /// Safe-to-show form for the public report wall.
    pub masked: String,
    pub span: (usize, usize),
    pub notes: Vec<Note>,
    #[serde(skip)]
    pub tags: Vec<&'static str>,
}

/// (keyword in a host, brand name, official registrable domains)
const BRANDS: &[(&str, &str, &[&str])] = &[
    ("sbi", "SBI", &["sbi.co.in", "onlinesbi.sbi", "sbicard.com", "sbilife.co.in", "sbimf.com"]),
    ("hdfc", "HDFC Bank", &["hdfcbank.com", "hdfc.com", "hdfclife.com", "hdfcergo.com", "hdfcsec.com"]),
    ("icici", "ICICI Bank", &["icicibank.com", "icicidirect.com", "iciciprulife.com", "icicilombard.com"]),
    ("axisbank", "Axis Bank", &["axisbank.com"]),
    ("kotak", "Kotak", &["kotak.com", "kotaksecurities.com"]),
    ("pnb", "Punjab National Bank", &["pnbindia.in", "netpnb.com"]),
    ("canara", "Canara Bank", &["canarabank.com"]),
    ("paytm", "Paytm", &["paytm.com", "paytm.in", "paytmbank.com", "paytmmoney.com"]),
    ("phonepe", "PhonePe", &["phonepe.com"]),
    ("gpay", "Google Pay", &["google.com"]),
    ("googlepay", "Google Pay", &["google.com"]),
    ("npci", "NPCI / UPI", &["npci.org.in"]),
    ("bhim", "BHIM UPI", &["bhimupi.org.in", "npci.org.in"]),
    ("upi", "UPI", &["npci.org.in", "bhimupi.org.in"]),
    ("rbi", "Reserve Bank of India", &["rbi.org.in"]),
    ("kyc", "your bank's KYC", &[]),
    ("incometax", "Income Tax Department", &[]),
    ("uidai", "UIDAI / Aadhaar", &[]),
    ("aadhaar", "UIDAI / Aadhaar", &[]),
    ("aadhar", "UIDAI / Aadhaar", &[]),
    ("epfo", "EPFO", &["epfindia.gov.in"]),
    ("indiapost", "India Post", &[]),
    ("ipost", "India Post", &[]),
    ("parivahan", "Parivahan", &[]),
    ("echallan", "e-Challan", &[]),
    ("challan", "e-Challan", &[]),
    ("fastag", "FASTag", &["ihmcl.co.in", "npci.org.in"]),
    ("amazon", "Amazon", &["amazon.in", "amazon.com", "amazonpay.in"]),
    ("flipkart", "Flipkart", &["flipkart.com"]),
    ("fedex", "FedEx", &["fedex.com"]),
    ("dhl", "DHL", &["dhl.com", "dhl.co.in"]),
    ("bluedart", "Blue Dart", &["bluedart.com"]),
    ("airtel", "Airtel", &["airtel.in", "airtel.com"]),
    ("jio", "Jio", &["jio.com", "jiomart.com"]),
    ("bescom", "BESCOM", &["bescom.co.in", "bescom.org"]),
    ("kbc", "KBC", &["sonyliv.com", "sonypicturesnetworks.com"]),
    ("sebi", "SEBI", &[]),
    ("whatsapp", "WhatsApp", &["whatsapp.com"]),
];

/// Extra official domains that don't carry a brand keyword.
const OFFICIAL_OTHER: &[&str] = &[
    "google.com", "youtube.com", "microsoft.com", "apple.com", "meesho.com", "myntra.com",
    "swiggy.com", "zomato.com", "irctc.co.in", "bsnl.co.in", "vi.in",
];

/// Labels used for near-miss spelling checks (hdfcbanl, paytrn, flipkarts ...).
const LOOKALIKE_BASE: &[(&str, &str)] = &[
    ("hdfcbank", "HDFC Bank"), ("icicibank", "ICICI Bank"), ("axisbank", "Axis Bank"), ("onlinesbi", "SBI"),
    ("paytm", "Paytm"), ("phonepe", "PhonePe"), ("flipkart", "Flipkart"), ("amazon", "Amazon"),
    ("bluedart", "Blue Dart"), ("incometax", "Income Tax Department"), ("indiapost", "India Post"),
    ("parivahan", "Parivahan"), ("kotak", "Kotak"), ("airtel", "Airtel"), ("whatsapp", "WhatsApp"),
    ("google", "Google"), ("npci", "NPCI"),
];

const SHORTENERS: &[&str] = &[
    "bit.ly", "tinyurl.com", "cutt.ly", "is.gd", "t.ly", "rb.gy", "shorturl.at", "tiny.cc", "ow.ly", "goo.gl",
    "s.id", "rebrand.ly", "shorte.st", "v.gd", "bitly.com", "tinu.be", "u.to", "clck.ru", "qr.ae",
];

const RISKY_TLDS: &[&str] = &[
    "xyz", "top", "icu", "click", "live", "shop", "online", "site", "buzz", "rest", "cyou", "sbs", "cfd", "lol",
    "monster", "vip", "work", "tk", "ml", "ga", "cf", "gq", "link", "info", "club", "bond", "pw", "loan", "win",
    "support", "help", "space", "fun", "store",
];

const TLDS: &[&str] = &[
    "com", "in", "net", "org", "co", "io", "me", "ly", "gl", "gd", "at", "cc", "id", "ai", "app", "biz", "us",
    "uk", "ru", "cn", "pk", "bank", "sbi", "gov", "be", "to", "ae",
];

const FREE_MAIL: &[&str] = &["gmail.com", "yahoo.com", "yahoo.in", "outlook.com", "hotmail.com", "rediffmail.com", "proton.me", "protonmail.com"];

const UPI_HANDLES: &[&str] = &[
    "ybl", "ibl", "axl", "okaxis", "oksbi", "okhdfcbank", "okicici", "paytm", "ptyes", "ptaxis", "pthdfc", "ptsbi",
    "upi", "apl", "yapl", "rapl", "axisbank", "icici", "sbi", "hdfcbank", "kotak", "kbl", "fbl", "ikwik",
    "freecharge", "jupiteraxis", "slice", "waaxis", "wasbi", "wahdfcbank", "waicici", "pingpay", "abfspay",
    "airtel", "jio", "idfcbank", "indus", "yesbank", "barodampay", "unionbank", "cnrb", "pnb", "aubank", "naviaxis",
    "superyes", "timecosmos", "dbs", "rbl", "postbank", "boi", "mahb", "cmsidfc",
];

const COUNTRIES: &[(&str, &str)] = &[
    ("855", "Cambodia"), ("856", "Laos"), ("880", "Bangladesh"), ("977", "Nepal"), ("971", "UAE"), ("254", "Kenya"),
    ("234", "Nigeria"), ("92", "Pakistan"), ("84", "Vietnam"), ("95", "Myanmar"), ("62", "Indonesia"),
    ("63", "Philippines"), ("60", "Malaysia"), ("66", "Thailand"), ("86", "China"), ("44", "the UK"),
    ("1", "the US or Canada"), ("7", "Russia"),
];

fn trim_token(t: &str, start: usize) -> (&str, usize) {
    let lead = t.len() - t.trim_start_matches(|c: char| "([{<\"'“‘*".contains(c)).len();
    let rest = &t[lead..];
    let body = rest.trim_end_matches(|c: char| ".,;:!?)]}>\"'”’*".contains(c));
    (body, start + lead)
}

/// Whitespace tokens with byte offsets.
fn tokens(text: &str) -> Vec<(&str, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if let Some(s) = start.take() {
                out.push((&text[s..i], s));
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start {
        out.push((&text[s..], s));
    }
    out
}

pub fn registrable(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() <= 2 {
        return labels.join(".");
    }
    let sl = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    let second_level = ["co.in", "org.in", "net.in", "gov.in", "ac.in", "bank.in", "nic.in", "res.in", "edu.in", "co.uk", "com.au", "gen.in", "firm.in", "ind.in"];
    if second_level.contains(&sl.as_str()) {
        labels[labels.len() - 3..].join(".")
    } else {
        sl
    }
}

fn host_is(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// Official zones that only verified owners can register.
fn official_zone(host: &str) -> Option<&'static str> {
    if host_is(host, "gov.in") || host_is(host, "nic.in") {
        Some("an Indian government (.gov.in) address")
    } else if host_is(host, "bank.in") {
        Some("a verified Indian bank (.bank.in) address")
    } else if host.ends_with(".sbi") || host == "sbi" {
        Some("SBI's own .sbi address")
    } else {
        None
    }
}

fn confusable(s: &str) -> String {
    s.replace("rn", "m").replace("vv", "w").replace('0', "o").replace('1', "l").replace('3', "e").replace('5', "s").replace('@', "a")
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

fn looks_like_domain(s: &str) -> bool {
    let host = s.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty() || !l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
        return false;
    }
    let tld = labels[labels.len() - 1];
    if !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if labels[..labels.len() - 1].iter().all(|l| l.chars().all(|c| c.is_ascii_digit())) {
        return false;
    }
    TLDS.contains(&tld) || RISKY_TLDS.contains(&tld)
}

fn mask_middle(s: &str, keep_l: usize, keep_r: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= keep_l + keep_r {
        return s.to_string();
    }
    let mut out: String = chars[..keep_l].iter().collect();
    out.push_str(&"•".repeat((chars.len() - keep_l - keep_r).min(6)));
    out.extend(&chars[chars.len() - keep_r..]);
    out
}

pub fn check_link(raw: &str, span: (usize, usize)) -> Option<Indicator> {
    let lower = raw.to_ascii_lowercase();
    let (no_scheme, insecure) = if let Some(r) = lower.strip_prefix("https://") {
        (r.to_string(), false)
    } else if let Some(r) = lower.strip_prefix("http://") {
        (r.to_string(), true)
    } else if lower.starts_with("www.") || looks_like_domain(&lower) {
        (lower.clone(), false)
    } else {
        return None;
    };
    let host_port = no_scheme.split(['/', '?', '#']).next().unwrap_or("").to_string();
    let host = host_port.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("").trim_end_matches('.').to_string();
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    let path = &no_scheme[host_port.len()..];
    let reg = registrable(&host);
    let mut notes = Vec::new();
    let mut tags = Vec::new();

    let is_ip = host.split('.').count() == 4 && host.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    let shortener = SHORTENERS.iter().any(|s| host_is(&host, s));
    let zone = official_zone(&host);
    let official_brand = BRANDS
        .iter()
        .find(|(_, _, doms)| doms.iter().any(|d| host_is(&host, d)))
        .map(|(_, name, _)| *name)
        .or_else(|| OFFICIAL_OTHER.iter().find(|d| host_is(&host, d)).map(|_| "a well-known company"));

    if lower.contains(".apk") {
        notes.push(Note { level: "bad", text: "Downloads an Android app file (.apk) from outside the Play Store. These apps can read your SMS and OTPs.".into() });
        tags.push("apk");
    }
    if is_ip {
        notes.push(Note { level: "bad", text: "Uses a raw number address instead of a name. Real companies don't.".into() });
        tags.push("ip");
    }
    if host.contains("xn--") {
        notes.push(Note { level: "bad", text: "Uses look-alike letters from other alphabets (punycode) to copy a real name.".into() });
        tags.push("puny");
    }
    if shortener {
        notes.push(Note { level: "warn", text: format!("{host} is a link shortener. It hides where the link really goes.") });
        tags.push("short");
    }
    if host == "wa.me" || host.ends_with("whatsapp.com") && path.contains("send") || host == "t.me" {
        notes.push(Note { level: "warn", text: "Moves the chat to WhatsApp or Telegram, where no one checks the sender.".into() });
        tags.push("chat");
    }

    if let Some(z) = zone {
        notes.push(Note { level: "ok", text: format!("{host} is {z}. Only verified owners can get these.") });
        tags.push("official");
    } else if let Some(b) = official_brand {
        notes.push(Note { level: "ok", text: format!("{reg} belongs to {b}.") });
        tags.push("official");
    } else if !shortener && !is_ip {
        // Brand words inside a host that is not the brand's own.
        let parts: Vec<&str> = host.split(['.', '-']).collect();
        let pretend = BRANDS.iter().find(|(kw, _, _)| {
            parts.iter().any(|p| {
                if kw.len() >= 5 {
                    p.contains(kw)
                } else {
                    *p == *kw || p.starts_with(kw) || p.ends_with(kw)
                }
            })
        });
        if let Some((_, name, _)) = pretend {
            notes.push(Note { level: "bad", text: format!("Uses the name {name}, but {reg} is not {name}'s real website.") });
            tags.push("lookalike");
        } else {
            let label = reg.split('.').next().unwrap_or("");
            let norm = confusable(label);
            if let Some((base, name)) = LOOKALIKE_BASE.iter().find(|(b, _)| {
                let d = edit_distance(&norm, b);
                label.len() >= 5 && (1..=2).contains(&d) || (norm == *b && label != *b)
            }) {
                notes.push(Note { level: "bad", text: format!("{reg} is spelled to look like {name} (\"{base}\"), but it isn't.") });
                tags.push("lookalike");
            } else {
                notes.push(Note { level: "warn", text: format!("{reg} is not a known bank, government or brand website.") });
                tags.push("unknown");
            }
        }
        let tld = host.rsplit('.').next().unwrap_or("");
        if RISKY_TLDS.contains(&tld) {
            notes.push(Note { level: "warn", text: format!(".{tld} addresses are cheap and often used for throw-away scam sites.") });
            tags.push("risky_tld");
        }
    }
    if insecure && zone.is_none() {
        notes.push(Note { level: "warn", text: "Not encrypted (http, not https).".into() });
    }

    let key = if shortener { format!("{host}{}", path.trim_end_matches('/')) } else { reg.clone() };
    let masked = if shortener { format!("{host}/…") } else { reg.clone() };
    Some(Indicator { kind: "link", value: raw.to_string(), key, masked, span, notes, tags })
}

fn check_at(raw: &str, span: (usize, usize)) -> Option<Indicator> {
    let lower = raw.to_ascii_lowercase();
    let (user, handle) = lower.split_once('@')?;
    if user.is_empty() || handle.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c)) {
        return None;
    }
    if !handle.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return None;
    }
    if handle.contains('.') {
        let mut notes = Vec::new();
        let mut tags = Vec::new();
        if FREE_MAIL.contains(&handle) {
            notes.push(Note { level: "warn", text: format!("A free {handle} address. Banks and government offices write from their own domain.") });
            tags.push("free_mail");
        } else if let Some(z) = official_zone(handle) {
            notes.push(Note { level: "ok", text: format!("{handle} is {z}.") });
            tags.push("official");
        }
        let masked = format!("{}@{handle}", mask_middle(user, 2, 0));
        return Some(Indicator { kind: "email", value: raw.to_string(), key: lower.clone(), masked, span, notes, tags });
    }
    let known = UPI_HANDLES.contains(&handle);
    let mut notes = vec![Note {
        level: "warn",
        text: if known {
            format!("A UPI ID (@{handle}). Money sent here goes to a person's account, not to any company or office.")
        } else {
            format!("Looks like a UPI ID (@{handle}).")
        },
    }];
    if user.chars().filter(|c| c.is_ascii_digit()).count() >= 10 {
        notes.push(Note { level: "warn", text: "The ID is built on a mobile number, so it's someone's personal account.".into() });
    }
    let masked = format!("{}@{handle}", mask_middle(user, 2, 0));
    Some(Indicator { kind: "upi", value: raw.to_string(), key: lower.clone(), masked, span, notes, tags: vec!["upi"] })
}

/// Scan for phone numbers: digit runs with spaces, dashes or brackets, optional leading +.
fn phones(text: &str) -> Vec<Indicator> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let starts = c.is_ascii_digit() || (c == b'+' && i + 1 < b.len() && b[i + 1].is_ascii_digit());
        let left_ok = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'@' || b[i - 1] == b'.' || b[i - 1] == b'/');
        if !(starts && left_ok) {
            i += 1;
            continue;
        }
        let s = i;
        let plus = c == b'+';
        if plus {
            i += 1;
        }
        let mut digits = String::new();
        let mut last_digit_end = i;
        while i < b.len() {
            let ch = b[i];
            if ch.is_ascii_digit() {
                digits.push(ch as char);
                i += 1;
                last_digit_end = i;
            } else if (ch == b' ' || ch == b'-' || ch == b'(' || ch == b')') && i + 1 < b.len() && (b[i + 1].is_ascii_digit() || b[i + 1] == b'(') && digits.len() < 13 {
                i += 1;
            } else {
                break;
            }
        }
        // amounts like 1,250.00 or 9.30 are never phone numbers
        let right_ok = last_digit_end >= b.len() || !(b[last_digit_end].is_ascii_alphanumeric() || b[last_digit_end] == b'@' || (b[last_digit_end] == b'.' && last_digit_end + 1 < b.len() && b[last_digit_end + 1].is_ascii_digit()) || b[last_digit_end] == b',');
        let span = (s, last_digit_end);
        i = last_digit_end.max(s + 1);
        if !right_ok || digits.len() < 10 {
            continue;
        }
        let raw = text[span.0..span.1].to_string();
        let mut notes = Vec::new();
        let mut tags = Vec::new();
        let key;
        let mobile = |d: &str| d.len() == 10 && matches!(d.as_bytes()[0], b'6'..=b'9');
        if plus && !digits.starts_with("91") {
            let country = COUNTRIES.iter().find(|(code, _)| digits.starts_with(code)).map(|(_, n)| *n).unwrap_or("outside India");
            notes.push(Note { level: "bad", text: format!("A foreign number ({country}). Indian banks, police and offices don't call or WhatsApp from abroad.") });
            tags.push("foreign");
            key = format!("+{digits}");
        } else {
            let local = if digits.len() == 12 && digits.starts_with("91") {
                digits[2..].to_string()
            } else if digits.len() == 11 && digits.starts_with('0') {
                digits[1..].to_string()
            } else {
                digits.clone()
            };
            if local.starts_with("1800") || local.starts_with("1860") {
                notes.push(Note { level: "ok", text: "A toll-free number format. Still, check it on the company's own website.".into() });
                tags.push("tollfree");
            } else if local.starts_with("1600") {
                notes.push(Note { level: "ok", text: "A 1600-series number, the series India set aside for calls from banks and financial firms.".into() });
                tags.push("1600");
            } else if mobile(&local) {
                notes.push(Note { level: "warn", text: "A personal mobile number. Offices and banks don't ask you to call someone's mobile.".into() });
                tags.push("mobile");
            } else if digits.len() > 13 {
                continue; // account or card numbers
            } else {
                tags.push("landline");
            }
            key = format!("+91{local}");
        }
        let masked = mask_middle(&key, 5, 2);
        out.push(Indicator { kind: "phone", value: raw, key, masked, span, notes, tags });
    }
    out
}

pub fn extract(text: &str) -> Vec<Indicator> {
    let mut out = Vec::new();
    for (tok, start) in tokens(text) {
        let (body, s) = trim_token(tok, start);
        if body.len() < 4 {
            continue;
        }
        let span = (s, s + body.len());
        if body.contains('@') && !body.contains('/') {
            if let Some(ind) = check_at(body, span) {
                out.push(ind);
            }
        } else if let Some(ind) = check_link(body, span) {
            out.push(ind);
        }
    }
    let taken: Vec<(usize, usize)> = out.iter().map(|i| i.span).collect();
    for p in phones(text) {
        if !taken.iter().any(|t| p.span.0 < t.1 && t.0 < p.span.1) {
            out.push(p);
        }
    }
    out.sort_by_key(|i| i.span.0);
    out
}

/// The brand that owns this host, if it is one of the known official brand domains
/// (banks, payment apps, government services). `None` for everything else.
pub fn brand_owner(host: &str) -> Option<&'static str> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    BRANDS.iter().find(|(_, _, doms)| doms.iter().any(|d| host_is(&host, d))).map(|(_, name, _)| *name)
}
