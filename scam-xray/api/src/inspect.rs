//! Link investigation: follows a link the way a phone would, reads the landing page,
//! and looks up who registered the domain and who hosts it. Only the link itself is
//! sent here, and only when the person asks for it.

use futures_util::future::{select, Either};
use futures_util::{pin_mut, StreamExt};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;
use worker::*;
use xray_engine::Note;

const MAX_HOPS: usize = 8;
const HOP_MS: u64 = 6000;
const LOOKUP_MS: u64 = 6000;
const PAGE_BYTES: usize = 96 * 1024;
const UA: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Mobile Safari/537.36";

#[derive(Serialize, Default)]
pub struct Hop {
    pub url: String,
    pub status: u16,
    pub how: &'static str, // "http" | "meta" | "script" | "final" | "error"
    pub note: Option<String>,
}

#[derive(Serialize, Default)]
pub struct Page {
    pub title: Option<String>,
    pub content_type: Option<String>,
    pub asks: Vec<&'static str>,
    pub forms: usize,
    pub apk: bool,
    pub bytes: usize,
}

#[derive(Serialize, Default, Clone)]
pub struct Domain {
    pub name: String,
    pub registered: Option<String>,
    pub age_days: Option<i64>,
    pub expires: Option<String>,
    pub updated: Option<String>,
    pub registrar: Option<String>,
    pub registrar_url: Option<String>,
    pub abuse_email: Option<String>,
    pub abuse_phone: Option<String>,
    pub owner: Option<String>,
    pub owner_country: Option<String>,
    pub owner_hidden: bool,
    pub nameservers: Vec<String>,
    pub status: Vec<String>,
    pub found: bool,
}

#[derive(Serialize, Default)]
pub struct Hosting {
    pub ips: Vec<String>,
    pub network: Option<String>,
    pub range: Option<String>,
    pub country: Option<String>,
    pub abuse_email: Option<String>,
    pub behind_cloudflare: bool,
}

#[derive(Serialize)]
pub struct Target {
    pub who: String,
    pub kind: &'static str, // "email" | "form"
    pub to: String,
    pub why: String,
}

#[derive(Serialize)]
pub struct Inspection {
    pub input: String,
    pub final_url: String,
    pub hops: Vec<Hop>,
    pub page: Option<Page>,
    pub domains: Vec<Domain>,
    pub hosting: Option<Hosting>,
    pub findings: Vec<Note>,
    pub targets: Vec<Target>,
    pub checked_at: f64,
}

fn bad(t: String) -> Note {
    Note { level: "bad", text: t }
}
fn warn(t: String) -> Note {
    Note { level: "warn", text: t }
}
fn ok(t: String) -> Note {
    Note { level: "ok", text: t }
}

async fn with_timeout(req: Request, ms: u64) -> Result<Response> {
    let ctl = AbortController::default();
    let sig = ctl.signal();
    let f = Fetch::Request(req);
    let fut = f.send_with_signal(&sig);
    let delay = Delay::from(Duration::from_millis(ms));
    pin_mut!(fut);
    pin_mut!(delay);
    match select(fut, delay).await {
        Either::Left((r, _)) => r,
        Either::Right(_) => {
            ctl.abort();
            Err(Error::RustError("timed out".into()))
        }
    }
}

fn get(url: &str, accept: &str, follow: bool) -> Result<Request> {
    let h = Headers::new();
    h.set("User-Agent", UA)?;
    h.set("Accept", accept)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(h).with_redirect(if follow { RequestRedirect::Follow } else { RequestRedirect::Manual });
    Request::new_with_init(url, &init)
}

async fn get_json(url: &str, accept: &str) -> Option<Value> {
    let req = get(url, accept, true).ok()?;
    let mut r = with_timeout(req, LOOKUP_MS).await.ok()?;
    if r.status_code() != 200 {
        return None;
    }
    r.json::<Value>().await.ok()
}

/// Is this a URL we are willing to visit?
pub fn allowed(u: &Url) -> std::result::Result<(), &'static str> {
    if u.scheme() != "http" && u.scheme() != "https" {
        return Err("Only http and https links can be checked");
    }
    if let Some(p) = u.port() {
        if p != 80 && p != 443 && p != 8080 && p != 8443 {
            return Err("That port can't be checked");
        }
    }
    match u.host() {
        None => Err("The link has no web address"),
        Some(url::Host::Domain(d)) => {
            let d = d.to_ascii_lowercase();
            if d == "localhost" || d.ends_with(".local") || d.ends_with(".internal") || !d.contains('.') {
                Err("That address is not on the public internet")
            } else {
                Ok(())
            }
        }
        Some(url::Host::Ipv4(ip)) => {
            if ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]) {
                Err("That address is not on the public internet")
            } else {
                Ok(())
            }
        }
        Some(url::Host::Ipv6(ip)) => {
            if ip.is_loopback() || ip.is_unspecified() || (ip.segments()[0] & 0xfe00) == 0xfc00 || (ip.segments()[0] & 0xffc0) == 0xfe80 {
                Err("That address is not on the public internet")
            } else {
                Ok(())
            }
        }
    }
}

async fn read_capped(r: &mut Response) -> Vec<u8> {
    let mut out = Vec::new();
    if let Ok(mut s) = r.stream() {
        while let Some(Ok(chunk)) = s.next().await {
            out.extend_from_slice(&chunk);
            if out.len() >= PAGE_BYTES {
                out.truncate(PAGE_BYTES);
                break;
            }
        }
    }
    out
}

fn between<'a>(hay: &'a str, lower: &str, open: &str, close: &str) -> Option<&'a str> {
    let s = lower.find(open)?;
    let s = s + lower[s..].find('>')? + 1;
    let e = s + lower[s..].find(close)?;
    hay.get(s..e)
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&nbsp;", " ")
}

/// Pull the target of a meta refresh or a plain script redirect, if any.
fn next_from_page(lower: &str, raw: &str) -> Option<(String, &'static str)> {
    if let Some(i) = lower.find("http-equiv=\"refresh\"").or_else(|| lower.find("http-equiv='refresh'")).or_else(|| lower.find("http-equiv=refresh")) {
        let tail = &lower[i..(i + 300).min(lower.len())];
        if let Some(u) = tail.find("url=") {
            let s = i + u + 4;
            let rest = &raw[s..(s + 400).min(raw.len())];
            let v: String = rest.trim_start_matches(['\'', '"']).chars().take_while(|c| !matches!(c, '"' | '\'' | '>' | ' ' | ';')).collect();
            if !v.is_empty() {
                return Some((decode_entities(&v), "meta"));
            }
        }
    }
    for pat in ["window.location.href=", "window.location.href =", "location.href=", "location.href =", "window.location=", "window.location =", "location.replace(", "window.location.replace("] {
        if let Some(i) = lower.find(pat) {
            let s = i + pat.len();
            let rest = raw[s..(s + 400).min(raw.len())].trim_start();
            let q = rest.chars().next()?;
            if q == '"' || q == '\'' {
                let v: String = rest[1..].chars().take_while(|c| *c != q).collect();
                if v.starts_with("http://") || v.starts_with("https://") || v.starts_with('/') {
                    return Some((v, "script"));
                }
            }
        }
    }
    None
}

fn scan_page(raw: &str) -> Page {
    let lower = raw.to_ascii_lowercase();
    let title = between(raw, &lower, "<title", "</title>").map(|t| decode_entities(t.trim()).chars().take(140).collect::<String>()).filter(|t| !t.is_empty());
    let mut asks = Vec::new();
    let fields: &[(&str, &[&str])] = &[
        ("Password", &["type=\"password\"", "type='password'", "type=password"]),
        ("Card number", &["cardnumber", "card_number", "card-number", "cardno", "card number", "cc-number", "ccnum"]),
        ("CVV", &["cvv", "cvc", "\"csc\""]),
        ("Card expiry", &["expiry", "exp_month", "exp-month", "expdate", "cc-exp"]),
        ("OTP", &["otp", "one time password", "one-time password"]),
        ("UPI PIN / MPIN", &["upi pin", "upipin", "mpin", "upi_pin"]),
        ("Aadhaar number", &["aadhaar", "aadhar"]),
        ("PAN number", &["pan number", "pancard", "pan_no", "pan card"]),
        ("Net-banking login", &["netbanking", "net banking", "user id", "userid", "customer id", "customerid"]),
        ("Date of birth", &["date of birth", "dob"]),
    ];
    // Only read the form fields themselves (tags and their labels), not scripts or body text.
    let mut fieldtext = String::new();
    for tag in ["<input", "<select", "<textarea", "<label"] {
        let mut from = 0;
        while let Some(i) = lower[from..].find(tag) {
            let s = from + i;
            let end = if tag == "<label" { lower[s..].find("</label>").map(|e| s + e) } else { lower[s..].find('>').map(|e| s + e) };
            let e = end.unwrap_or(lower.len()).min(s + 400);
            let piece = &lower[s..e];
            if !(piece.contains("type=\"hidden\"") || piece.contains("type='hidden'") || piece.contains("type=hidden")) {
                fieldtext.push_str(piece);
                fieldtext.push(' ');
            }
            from = e.max(s + 1);
            if fieldtext.len() > 20_000 {
                break;
            }
        }
    }
    if !fieldtext.is_empty() {
        for (label, pats) in fields {
            if pats.iter().any(|p| fieldtext.contains(p)) {
                asks.push(*label);
            }
        }
    }
    let apk = lower.contains(".apk\"") || lower.contains(".apk'") || lower.contains(".apk?");
    Page { title, content_type: None, asks, forms: lower.matches("<form").count(), apk, bytes: raw.len() }
}

fn vcard(e: &Value, key: &str) -> Option<String> {
    e.get("vcardArray")?.get(1)?.as_array()?.iter().find_map(|f| {
        let a = f.as_array()?;
        if a.first()?.as_str()? != key {
            return None;
        }
        match a.get(3)? {
            Value::String(s) if !s.trim().is_empty() => Some(s.trim().trim_start_matches("tel:").trim_start_matches("mailto:").to_string()),
            Value::Array(parts) if key == "adr" => {
                let cc = a.get(1).and_then(|p| p.get("cc")).and_then(|c| c.as_str()).map(|s| s.to_string());
                cc.or_else(|| parts.last().and_then(|p| p.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()))
            }
            _ => None,
        }
    })
}

fn roles(e: &Value) -> Vec<String> {
    e.get("roles").and_then(|r| r.as_array()).map(|r| r.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default()
}

fn walk<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    if let Some(list) = v.get("entities").and_then(|e| e.as_array()) {
        for e in list {
            out.push(e);
            walk(e, out);
        }
    }
}

fn is_hidden(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    ["redacted", "privacy", "private", "proxy", "withheld", "not disclosed", "data protected", "gdpr", "whoisguard", "domains by proxy", "contact privacy"].iter().any(|k| l.contains(k))
}

fn days_since(iso: &str, now_ms: f64) -> Option<i64> {
    let d = js_sys::Date::parse(iso);
    (!d.is_nan()).then(|| ((now_ms - d) / 86_400_000.0).floor() as i64)
}

fn apply_rdap(d: &mut Domain, v: &Value, now_ms: f64) {
    d.found = true;
    if let Some(evs) = v.get("events").and_then(|e| e.as_array()) {
        for e in evs {
            let (Some(a), Some(t)) = (e.get("eventAction").and_then(|x| x.as_str()), e.get("eventDate").and_then(|x| x.as_str())) else { continue };
            match a {
                "registration" if d.registered.is_none() => {
                    d.registered = Some(t.to_string());
                    d.age_days = days_since(t, now_ms);
                }
                "expiration" if d.expires.is_none() => d.expires = Some(t.to_string()),
                "last changed" if d.updated.is_none() => d.updated = Some(t.to_string()),
                _ => {}
            }
        }
    }
    if d.nameservers.is_empty() {
        if let Some(ns) = v.get("nameservers").and_then(|n| n.as_array()) {
            d.nameservers = ns.iter().filter_map(|n| n.get("ldhName").and_then(|x| x.as_str()).map(|s| s.to_ascii_lowercase())).take(4).collect();
        }
    }
    if d.status.is_empty() {
        if let Some(st) = v.get("status").and_then(|s| s.as_array()) {
            d.status = st.iter().filter_map(|s| s.as_str().map(|x| x.to_string())).take(6).collect();
        }
    }
    let mut all = Vec::new();
    walk(v, &mut all);
    for e in all {
        let r = roles(e);
        if r.iter().any(|x| x == "registrar") && d.registrar.is_none() {
            d.registrar = vcard(e, "fn").or_else(|| vcard(e, "org"));
            d.registrar_url = e.get("links").and_then(|l| l.as_array()).and_then(|l| l.iter().find_map(|x| x.get("href").and_then(|h| h.as_str()).filter(|h| !h.contains("rdap")).map(|s| s.to_string())));
        }
        if r.iter().any(|x| x == "abuse") {
            if d.abuse_email.is_none() {
                d.abuse_email = vcard(e, "email");
            }
            if d.abuse_phone.is_none() {
                d.abuse_phone = vcard(e, "tel");
            }
        }
        if r.iter().any(|x| x == "registrant") {
            let name = vcard(e, "org").or_else(|| vcard(e, "fn"));
            let remarks = e.get("remarks").map(|x| x.to_string()).unwrap_or_default();
            match name {
                Some(n) if !is_hidden(&n) && !is_hidden(&remarks) => {
                    d.owner = Some(n);
                    d.owner_hidden = false;
                }
                _ => d.owner_hidden = d.owner.is_none(),
            }
            if d.owner_country.is_none() {
                d.owner_country = vcard(e, "adr").filter(|c| c.len() <= 3 || !is_hidden(c));
            }
        }
    }
}

async fn rdap_domain(name: &str, now_ms: f64) -> Domain {
    let mut d = Domain { name: name.to_string(), owner_hidden: true, ..Default::default() };
    let Some(v) = get_json(&format!("https://rdap.org/domain/{name}"), "application/rdap+json, application/json").await else { return d };
    apply_rdap(&mut d, &v, now_ms);
    // Thin registries (.com/.net) keep owner details at the registrar's own RDAP server.
    let related = v.get("links").and_then(|l| l.as_array()).and_then(|l| {
        l.iter().find_map(|x| {
            let rel = x.get("rel").and_then(|r| r.as_str())?;
            let href = x.get("href").and_then(|h| h.as_str())?;
            (rel == "related" && href.starts_with("https://") && href.contains("domain")).then(|| href.to_string())
        })
    });
    if let Some(href) = related {
        if let Some(v2) = get_json(&href, "application/rdap+json, application/json").await {
            apply_rdap(&mut d, &v2, now_ms);
        }
    }
    if d.owner.is_none() {
        d.owner_hidden = true;
    }
    d
}

async fn hosting(host: &str) -> Option<Hosting> {
    let mut h = Hosting::default();
    if host.parse::<std::net::IpAddr>().is_ok() {
        h.ips.push(host.to_string());
    } else {
        let v = get_json(&format!("https://cloudflare-dns.com/dns-query?name={host}&type=A"), "application/dns-json").await?;
        h.ips = v.get("Answer")?.as_array()?.iter().filter(|a| a.get("type").and_then(|t| t.as_u64()) == Some(1)).filter_map(|a| a.get("data").and_then(|d| d.as_str()).map(|s| s.to_string())).take(4).collect();
    }
    let ip = h.ips.first()?.clone();
    if let Some(v) = get_json(&format!("https://rdap.org/ip/{ip}"), "application/rdap+json, application/json").await {
        h.network = v.get("name").and_then(|x| x.as_str()).map(|s| s.to_string());
        h.country = v.get("country").and_then(|x| x.as_str()).map(|s| s.to_string());
        let (s, e) = (v.get("startAddress").and_then(|x| x.as_str()), v.get("endAddress").and_then(|x| x.as_str()));
        if let (Some(s), Some(e)) = (s, e) {
            h.range = Some(format!("{s} – {e}"));
        }
        let mut all = Vec::new();
        walk(&v, &mut all);
        for e in &all {
            if roles(e).iter().any(|r| r == "abuse") {
                if let Some(m) = vcard(e, "email") {
                    h.abuse_email = Some(m);
                    break;
                }
            }
        }
        let owner_names: String = all.iter().filter_map(|e| vcard(e, "fn")).collect::<Vec<_>>().join(" ");
        h.behind_cloudflare = format!("{} {}", h.network.clone().unwrap_or_default(), owner_names).to_ascii_lowercase().contains("cloudflare");
    }
    Some(h)
}

pub async fn run(input: &str, now_ms: f64) -> std::result::Result<Inspection, String> {
    let start = Url::parse(input.trim()).map_err(|_| "That doesn't look like a web address".to_string())?;
    allowed(&start).map_err(|e| e.to_string())?;

    let mut hops: Vec<Hop> = Vec::new();
    let mut page: Option<Page> = None;
    let mut cur = start.clone();
    let mut findings: Vec<Note> = Vec::new();
    for _ in 0..MAX_HOPS {
        let req = get(cur.as_str(), "text/html,application/xhtml+xml,*/*;q=0.8", false).map_err(|_| "Bad link".to_string())?;
        let mut resp = match with_timeout(req, HOP_MS).await {
            Ok(r) => r,
            Err(e) => {
                let msg = if e.to_string().contains("timed out") { "No answer within 6 seconds" } else { "Couldn't connect" };
                hops.push(Hop { url: cur.to_string(), status: 0, how: "error", note: Some(msg.into()) });
                break;
            }
        };
        let status = resp.status_code();
        if (300..400).contains(&status) {
            let loc = resp.headers().get("Location").ok().flatten();
            hops.push(Hop { url: cur.to_string(), status, how: "http", note: None });
            let Some(loc) = loc else { break };
            match cur.join(&loc) {
                Ok(next) if allowed(&next).is_ok() => cur = next,
                _ => {
                    findings.push(warn(format!("Tries to send you to a non-web address ({})", loc.chars().take(60).collect::<String>())));
                    break;
                }
            }
            continue;
        }
        let ctype = resp.headers().get("Content-Type").ok().flatten().unwrap_or_default().to_ascii_lowercase();
        let disp = resp.headers().get("Content-Disposition").ok().flatten().unwrap_or_default().to_ascii_lowercase();
        if ctype.contains("android.package-archive") || disp.contains(".apk") || cur.path().to_ascii_lowercase().ends_with(".apk") {
            hops.push(Hop { url: cur.to_string(), status, how: "final", note: Some("Downloads an Android app (APK)".into()) });
            page = Some(Page { content_type: Some(ctype), apk: true, ..Default::default() });
            break;
        }
        if ctype.contains("html") || ctype.is_empty() {
            let body = read_capped(&mut resp).await;
            let raw = String::from_utf8_lossy(&body).to_string();
            let lower = raw.to_ascii_lowercase();
            if let Some((next, how)) = next_from_page(&lower, &raw) {
                if let Ok(n) = cur.join(&next) {
                    if allowed(&n).is_ok() && n != cur && hops.len() + 1 < MAX_HOPS {
                        hops.push(Hop { url: cur.to_string(), status, how, note: Some(if how == "meta" { "Page forwards you automatically".into() } else { "Page forwards you with a script".into() }) });
                        cur = n;
                        continue;
                    }
                }
            }
            let mut p = scan_page(&raw);
            p.content_type = Some(ctype);
            page = Some(p);
        } else {
            page = Some(Page { content_type: Some(ctype), ..Default::default() });
        }
        hops.push(Hop { url: cur.to_string(), status, how: "final", note: None });
        break;
    }

    let final_url = cur.to_string();
    let first_host = start.host_str().unwrap_or("").to_ascii_lowercase();
    let final_host = cur.host_str().unwrap_or("").to_ascii_lowercase();
    let first_reg = xray_engine::registrable_domain(&first_host);
    let final_reg = xray_engine::registrable_domain(&final_host);

    let is_ip = |h: &str| h.parse::<std::net::IpAddr>().is_ok();
    let mut names = Vec::new();
    for r in [&first_reg, &final_reg] {
        if !is_ip(r) && !names.contains(r) {
            names.push(r.clone());
        }
    }
    let mut domains = Vec::new();
    for n in &names {
        domains.push(rdap_domain(n, now_ms).await);
    }
    let host = hosting(&final_host).await;

    // ---------- findings ----------
    let redirects = hops.iter().filter(|h| h.how != "final" && h.how != "error").count();
    let final_notes = xray_engine::link_notes(&final_url).map(|(_, n)| n).unwrap_or_default();
    let official = final_notes.iter().any(|n| n.level == "ok");
    if official {
        findings.push(ok(format!("It ends on {final_reg}, an official website.")));
    } else if first_reg != final_reg {
        findings.push(warn(format!("The link hides where it goes: {first_reg} sends you on to {final_reg}.")));
    }
    if redirects >= 3 {
        findings.push(warn(format!("Bounces through {redirects} redirects before landing. Scam links do this to dodge blocklists.")));
    }
    for n in final_notes.iter().filter(|n| n.level != "ok" && !n.text.contains("is not a known")) {
        findings.push(n.clone());
    }
    for d in &domains {
        match d.age_days {
            Some(a) if a < 30 => findings.push(bad(format!("{} was registered only {a} day{} ago. Scam sites are usually days or weeks old.", d.name, if a == 1 { "" } else { "s" }))),
            Some(a) if a < 180 => findings.push(warn(format!("{} is new: registered about {} months ago.", d.name, (a / 30).max(1)))),
            Some(a) if a >= 730 => findings.push(ok(format!("{} has existed for {} years.", d.name, a / 365))),
            _ => {}
        }
        if d.found && d.owner_hidden && !official && d.age_days.map(|a| a < 365).unwrap_or(true) {
            findings.push(warn(format!("The owner of {} is hidden behind a privacy service, and the domain is new.", d.name)));
        }
        if !d.found && !is_ip(&d.name) {
            findings.push(warn(format!("No public registration record found for {}.", d.name)));
        }
    }
    if let Some(p) = &page {
        if p.apk {
            findings.push(bad("The link downloads an Android app file (APK). Don't install it: these apps read your SMS and OTPs.".into()));
        }
        if !p.asks.is_empty() {
            let sensitive = p.asks.iter().any(|a| matches!(*a, "Password" | "Card number" | "CVV" | "OTP" | "UPI PIN / MPIN" | "Net-banking login"));
            let list = p.asks.join(", ");
            if official {
                findings.push(ok(format!("The page has fields for: {list}. It's the real site, but only use it when you opened it yourself, not from a message.")));
            } else if sensitive {
                findings.push(bad(format!("The page asks for: {list}. Never type these into a page you reached from a message.")));
            } else {
                findings.push(warn(format!("The page asks for: {list}.")));
            }
        }
        if let Some(t) = &p.title {
            {
                let tl = t.to_ascii_lowercase();
                let brands = ["sbi", "state bank", "hdfc", "icici", "axis", "kotak", "paytm", "phonepe", "income tax", "india post", "parivahan", "aadhaar", "uidai", "amazon", "flipkart", "fedex", "dhl", "bescom", "electricity"];
                if let Some(b) = brands.iter().find(|b| tl.contains(*b)) {
                    if !official {
                        findings.push(bad(format!("The page calls itself \"{}\" (mentions {b}), but the site isn't the real one.", t.chars().take(60).collect::<String>())));
                    }
                }
            }
        }
    }
    if hops.last().map(|h| h.how == "error").unwrap_or(false) {
        findings.push(warn("The site didn't answer. It may already be taken down, or it may hide from checkers. The details below still help a report.".into()));
    }
    if let Some(h) = &host {
        if h.behind_cloudflare {
            findings.push(warn("Hidden behind Cloudflare, so the real server isn't visible. Cloudflare takes abuse reports for sites it fronts.".into()));
        }
    }

    // ---------- where to report ----------
    let mut targets = Vec::new();
    for d in &domains {
        if let Some(m) = &d.abuse_email {
            targets.push(Target { who: format!("{} (registrar of {})", d.registrar.clone().unwrap_or_else(|| "Registrar".into()), d.name), kind: "email", to: m.clone(), why: "Can suspend the domain name.".into() });
        }
    }
    if let Some(h) = &host {
        if h.behind_cloudflare {
            targets.push(Target { who: "Cloudflare".into(), kind: "form", to: "https://abuse.cloudflare.com/phishing".into(), why: "Fronts the site; passes reports to the real host.".into() });
        } else if let Some(m) = &h.abuse_email {
            targets.push(Target { who: format!("{} (web host)", h.network.clone().unwrap_or_else(|| "Hosting network".into())), kind: "email", to: m.clone(), why: "Can take the site offline.".into() });
        }
    }
    targets.push(Target { who: "Google Safe Browsing".into(), kind: "form", to: format!("https://safebrowsing.google.com/safebrowsing/report_phish/?url={}", urlencode(&final_url)), why: "Gets the site a red warning screen in Chrome, Android and other browsers.".into() });

    Ok(Inspection { input: start.to_string(), final_url, hops, page, domains, hosting: host, findings, targets, checked_at: now_ms })
}

pub fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_private() {
        for u in ["http://127.0.0.1/", "http://10.0.0.5/", "http://192.168.1.1/x", "http://localhost/", "ftp://example.com/", "http://[::1]/", "http://example.com:22/"] {
            assert!(allowed(&Url::parse(u).unwrap()).is_err(), "{u}");
        }
        assert!(allowed(&Url::parse("https://example.com/a").unwrap()).is_ok());
    }

    #[test]
    fn page_scan() {
        let p = scan_page("<html><head><title>SBI YONO &amp; KYC</title><script>var otp=1; cvv()</script></head><form><input type=hidden name=cvv><input name=userid><input type=\"password\"><input name=otp></form></html>");
        assert_eq!(p.title.as_deref(), Some("SBI YONO & KYC"));
        assert!(p.asks.contains(&"Password") && p.asks.contains(&"OTP"), "{:?}", p.asks);
        assert!(!p.asks.contains(&"CVV"), "hidden fields and scripts don't count: {:?}", p.asks);
        let raw = "<meta http-equiv=\"refresh\" content=\"0; url=https://evil.example/x\">";
        assert_eq!(next_from_page(&raw.to_ascii_lowercase(), raw), Some(("https://evil.example/x".into(), "meta")));
        let raw = "<script>window.location.href = 'https://a.example/b'</script>";
        assert_eq!(next_from_page(&raw.to_ascii_lowercase(), raw), Some(("https://a.example/b".into(), "script")));
    }

    #[test]
    fn rdap_parse() {
        let v: Value = serde_json::from_str(r#"{"events":[{"eventAction":"registration","eventDate":"2026-12-01T00:00:00Z"}],
          "nameservers":[{"ldhName":"NS1.EXAMPLE.NET"}],
          "entities":[{"roles":["registrar"],"vcardArray":["vcard",[["fn",{},"text","Some Registrar Ltd"]]],
             "entities":[{"roles":["abuse"],"vcardArray":["vcard",[["email",{},"text","abuse@registrar.example"],["tel",{"type":"voice"},"uri","tel:+1.5555550100"]]]}]},
           {"roles":["registrant"],"vcardArray":["vcard",[["fn",{},"text","REDACTED FOR PRIVACY"],["adr",{"cc":"IN"},"text",["","","","","","",""]]]]}]}"#).unwrap();
        let mut all = Vec::new();
        walk(&v, &mut all);
        assert_eq!(all.len(), 3);
        let reg = all.iter().find(|e| roles(e).contains(&"registrar".to_string())).unwrap();
        assert_eq!(vcard(reg, "fn").as_deref(), Some("Some Registrar Ltd"));
        let ab = all.iter().find(|e| roles(e).contains(&"abuse".to_string())).unwrap();
        assert_eq!(vcard(ab, "email").as_deref(), Some("abuse@registrar.example"));
        assert_eq!(vcard(ab, "tel").as_deref(), Some("+1.5555550100"));
        let rg = all.iter().find(|e| roles(e).contains(&"registrant".to_string())).unwrap();
        assert!(is_hidden(&vcard(rg, "fn").unwrap()));
        assert_eq!(vcard(rg, "adr").as_deref(), Some("IN"));
    }

    #[test]
    fn encodes() {
        assert_eq!(urlencode("https://a.b/c?d=1"), "https%3A%2F%2Fa.b%2Fc%3Fd%3D1");
    }
}
