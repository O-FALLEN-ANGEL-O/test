//! Scam X-ray crowd list — Cloudflare Worker in Rust, backed by D1.
//!
//!   GET  /api/health
//!   GET  /api/lookup?h=<hex>,<hex>   how often each fingerprint was reported (max 20)
//!   POST /api/report                 { items: [{kind, h, masked}], family?, channel }
//!   GET  /api/feed                   latest reports, masked
//!   GET  /api/stats                  reports in the last 30 days, by scam family
//!   GET  /api/inspect?url=<link>     follows one link and looks up its domain and host (see inspect.rs)
//!
//! Privacy: the message itself never reaches this Worker. The browser runs the
//! engine locally and sends only SHA-256 fingerprints of numbers, links and UPI
//! IDs plus a masked label. Reporter IPs are kept only as salted hashes.
//!
//! Secret (wrangler secret put): IP_SALT.

mod inspect;

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use worker::wasm_bindgen::JsValue;
use worker::*;

const KINDS: [&str; 4] = ["phone", "link", "upi", "email"];
const CHANNELS: [&str; 5] = ["sms", "whatsapp", "call", "email", "other"];
const MAX_ITEMS: usize = 8;
const MAX_LOOKUP: usize = 20;
const REPORTS_PER_DAY: f64 = 15.0;
const DAY_MS: f64 = 86_400_000.0;
const INSPECTIONS_PER_DAY: f64 = 40.0;

fn now_ms() -> f64 {
    Date::now().as_millis() as f64
}

fn json_error(msg: &str, status: u16) -> Result<Response> {
    Ok(Response::from_json(&json!({ "error": msg }))?.with_status(status))
}

fn s(v: &str) -> JsValue {
    JsValue::from_str(v)
}

fn n(v: f64) -> JsValue {
    JsValue::from_f64(v)
}

fn db(env: &Env) -> Result<D1Database> {
    env.d1("DB")
}

fn is_hash(h: &str) -> bool {
    h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Masked labels are shown publicly, so allow only a short, plain set of characters.
fn clean_masked(m: &str) -> Option<String> {
    let m = m.trim();
    let ok = !m.is_empty()
        && m.chars().count() <= 40
        && m.chars().all(|c| c.is_ascii_alphanumeric() || "+.-_@/•…".contains(c));
    ok.then(|| m.to_string())
}

/// A masked label must not reveal more than the engine's own masking does.
fn masked_fits(kind: &str, m: &str) -> bool {
    match kind {
        "phone" => m.contains('•') && m.chars().filter(|c| c.is_ascii_digit()).count() <= 7,
        "upi" | "email" => m.contains('•') || m.split('@').next().map(|u| u.len() <= 2).unwrap_or(false),
        _ => true, // link labels are a bare domain or "shortener/…"
    }
}

fn reporter_hash(req: &Request, env: &Env) -> Option<String> {
    let salt = env.secret("IP_SALT").ok().map(|s| s.to_string()).filter(|s| !s.is_empty())?;
    let ip = req.headers().get("CF-Connecting-IP").ok().flatten().unwrap_or_else(|| "local".into());
    let digest = Sha256::digest(format!("{salt}:{ip}").as_bytes());
    Some(digest[..12].iter().map(|b| format!("{b:02x}")).collect())
}

fn security_headers(mut r: Response) -> Result<Response> {
    let h = r.headers_mut();
    h.set("X-Content-Type-Options", "nosniff")?;
    h.set("Referrer-Policy", "no-referrer")?;
    if h.get("Cache-Control")?.is_none() {
        h.set("Cache-Control", "no-store")?;
    }
    Ok(r)
}

// ---------- types ----------

#[derive(Deserialize)]
struct ItemIn {
    kind: String,
    h: String,
    masked: String,
}

#[derive(Deserialize)]
struct ReportIn {
    items: Vec<ItemIn>,
    family: Option<String>,
    channel: String,
    /// Honeypot field; real visitors never fill it.
    website: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct LookupRow {
    h: String,
    reports: f64,
    last_seen: f64,
    family: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct FeedRow {
    id: f64,
    at: f64,
    family: Option<String>,
    channel: String,
    kind: String,
    masked: String,
}

#[derive(Deserialize, Serialize)]
struct FamilyRow {
    family: Option<String>,
    n: f64,
}

// ---------- handlers ----------

async fn lookup(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let url = req.url()?;
    let raw = url.query_pairs().find(|(k, _)| k == "h").map(|(_, v)| v.to_string()).unwrap_or_default();
    let mut hashes: Vec<String> = raw.split(',').map(|h| h.trim().to_ascii_lowercase()).filter(|h| is_hash(h)).collect();
    hashes.sort();
    hashes.dedup();
    hashes.truncate(MAX_LOOKUP);
    if hashes.is_empty() {
        return Response::from_json(&json!({ "results": [] }));
    }
    let marks = (1..=hashes.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(",");
    // Count distinct reporters, so one person can't inflate a number.
    let sql = format!(
        "SELECT i.h AS h, COUNT(DISTINCT r.reporter) AS reports, MAX(r.created_at) AS last_seen,
                (SELECT r2.family FROM report_items i2 JOIN reports r2 ON r2.id = i2.report_id
                  WHERE i2.h = i.h AND r2.family IS NOT NULL
                  GROUP BY r2.family ORDER BY COUNT(*) DESC LIMIT 1) AS family
           FROM report_items i JOIN reports r ON r.id = i.report_id
          WHERE i.h IN ({marks})
          GROUP BY i.h"
    );
    let args: Vec<JsValue> = hashes.iter().map(|h| s(h)).collect();
    let rows: Vec<LookupRow> = db(&ctx.env)?.prepare(&sql).bind(&args)?.all().await?.results()?;
    let mut resp = Response::from_json(&json!({ "results": rows }))?;
    resp.headers_mut().set("Cache-Control", "public, max-age=60")?;
    Ok(resp)
}

async fn report(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let Ok(input) = req.json::<ReportIn>().await else { return json_error("Invalid request", 400) };
    if input.website.as_deref().map(|w| !w.trim().is_empty()).unwrap_or(false) {
        return Response::from_json(&json!({ "ok": true })); // bots learn nothing
    }
    let Some(reporter) = reporter_hash(&req, &ctx.env) else {
        return json_error("Reporting is not set up on this server yet", 503);
    };
    if !CHANNELS.contains(&input.channel.as_str()) {
        return json_error("Unknown channel", 400);
    }
    let family = match input.family.as_deref().map(str::trim).filter(|f| !f.is_empty()) {
        Some(f) if xray_engine::FAMILIES.iter().any(|x| x.id == f) => Some(f.to_string()),
        Some(_) => return json_error("Unknown scam family", 400),
        None => None,
    };
    let mut items: Vec<(String, String, String)> = Vec::new();
    for it in input.items.iter().take(MAX_ITEMS) {
        let h = it.h.trim().to_ascii_lowercase();
        let Some(masked) = clean_masked(&it.masked) else { return json_error("Invalid label", 400) };
        if !KINDS.contains(&it.kind.as_str()) || !is_hash(&h) || !masked_fits(&it.kind, &masked) {
            return json_error("Invalid item", 400);
        }
        if !items.iter().any(|x| x.1 == h) {
            items.push((it.kind.clone(), h, masked));
        }
    }
    if items.is_empty() {
        return json_error("Nothing to report: no number, link or UPI ID was found", 400);
    }

    let d = db(&ctx.env)?;
    let now = now_ms();
    let recent: Option<f64> = d
        .prepare("SELECT COUNT(*) AS n FROM reports WHERE reporter = ?1 AND created_at > ?2")
        .bind(&[s(&reporter), n(now - DAY_MS)])?
        .first(Some("n"))
        .await?;
    if recent.unwrap_or(0.0) >= REPORTS_PER_DAY {
        return json_error("Thanks! You've hit today's report limit. Try again tomorrow.", 429);
    }

    let id: Option<f64> = d
        .prepare("INSERT INTO reports (created_at, family, channel, reporter) VALUES (?1, ?2, ?3, ?4) RETURNING id")
        .bind(&[n(now), family.as_deref().map(s).unwrap_or(JsValue::NULL), s(&input.channel), s(&reporter)])?
        .first(Some("id"))
        .await?;
    let Some(id) = id else { return json_error("Could not save", 500) };
    let mut stmts = Vec::new();
    for (kind, h, masked) in &items {
        stmts.push(d.prepare("INSERT INTO report_items (report_id, kind, h, masked) VALUES (?1, ?2, ?3, ?4)").bind(&[n(id), s(kind), s(h), s(masked)])?);
    }
    d.batch(stmts).await?;
    Ok(Response::from_json(&json!({ "ok": true, "saved": items.len() }))?.with_status(201))
}

async fn feed(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let rows: Vec<FeedRow> = db(&ctx.env)?
        .prepare(
            "SELECT r.id AS id, r.created_at AS at, r.family AS family, r.channel AS channel, i.kind AS kind, i.masked AS masked
               FROM reports r JOIN report_items i ON i.report_id = r.id
              ORDER BY r.created_at DESC LIMIT 60",
        )
        .all()
        .await?
        .results()?;
    let mut resp = Response::from_json(&json!({ "items": rows }))?;
    resp.headers_mut().set("Cache-Control", "public, max-age=30")?;
    Ok(resp)
}

async fn stats(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let d = db(&ctx.env)?;
    let since = now_ms() - 30.0 * DAY_MS;
    let rows: Vec<FamilyRow> = d
        .prepare("SELECT family, COUNT(*) AS n FROM reports WHERE created_at > ?1 GROUP BY family ORDER BY n DESC")
        .bind(&[n(since)])?
        .all()
        .await?
        .results()?;
    let total: Option<f64> = d.prepare("SELECT COUNT(*) AS n FROM reports").first(Some("n")).await?;
    let mut resp = Response::from_json(&json!({ "total": total.unwrap_or(0.0), "families": rows, "since": since }))?;
    resp.headers_mut().set("Cache-Control", "public, max-age=60")?;
    Ok(resp)
}

async fn inspect_link(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let url = req.url()?;
    let target = url.query_pairs().find(|(k, _)| k == "url").map(|(_, v)| v.to_string()).unwrap_or_default();
    let target = target.trim();
    if target.is_empty() || target.len() > 2048 {
        return json_error("Give one link to check", 400);
    }
    let target = if target.contains("://") { target.to_string() } else { format!("http://{target}") };

    // Same link checked recently? Serve the saved answer for an hour.
    let digest = Sha256::digest(target.as_bytes());
    let key = format!("https://cache.scam-xray.internal/inspect/v2/{}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>());
    let cache = Cache::default();
    if let Ok(Some(mut hit)) = cache.get(key.as_str(), false).await {
        // Cached responses have locked headers; copy the body into a fresh one.
        let mut fresh = Response::ok(hit.text().await?)?;
        fresh.headers_mut().set("Content-Type", "application/json")?;
        fresh.headers_mut().set("Cache-Control", "public, max-age=3600")?;
        return Ok(fresh);
    }

    let Some(reporter) = reporter_hash(&req, &ctx.env) else {
        return json_error("Link checks are not set up on this server yet", 503);
    };
    let d = db(&ctx.env)?;
    let now = now_ms();
    let recent: Option<f64> = d
        .prepare("SELECT COUNT(*) AS n FROM inspections WHERE reporter = ?1 AND created_at > ?2")
        .bind(&[s(&reporter), n(now - DAY_MS)])?
        .first(Some("n"))
        .await?;
    if recent.unwrap_or(0.0) >= INSPECTIONS_PER_DAY {
        return json_error("You've reached today's limit for link checks. Try again tomorrow.", 429);
    }
    d.prepare("INSERT INTO inspections (reporter, created_at) VALUES (?1, ?2)").bind(&[s(&reporter), n(now)])?.run().await?;

    match inspect::run(&target, now).await {
        Ok(result) => {
            let mut resp = Response::from_json(&result)?;
            resp.headers_mut().set("Cache-Control", "public, max-age=3600")?;
            if let Ok(copy) = resp.cloned() {
                let _ = cache.put(key.as_str(), copy).await;
            }
            Ok(resp)
        }
        Err(msg) => json_error(&msg, 400),
    }
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    // The site and the API share an origin; reject cross-site writes.
    if req.method() != Method::Get && req.method() != Method::Head {
        let origin = req.headers().get("Origin")?.unwrap_or_default();
        let own = req.url()?.origin().ascii_serialization();
        if !origin.is_empty() && origin != own {
            return security_headers(json_error("Cross-site request blocked", 403)?);
        }
    }
    let resp = Router::new()
        .get("/api/health", |_, _| Response::from_json(&json!({ "ok": true })))
        .get_async("/api/lookup", lookup)
        .post_async("/api/report", report)
        .get_async("/api/feed", feed)
        .get_async("/api/stats", stats)
        .get_async("/api/inspect", inspect_link)
        .or_else_any_method_async("/api/*path", |_, _| async { json_error("Not found", 404) })
        .run(req, env)
        .await;
    match resp {
        Ok(r) => security_headers(r),
        Err(e) => {
            console_error!("api error: {e}");
            security_headers(json_error("Server error", 500)?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes() {
        assert!(is_hash(&"a".repeat(64)));
        assert!(!is_hash(&"A".repeat(64)));
        assert!(!is_hash("abc"));
    }

    #[test]
    fn masks() {
        assert!(masked_fits("phone", "+9198••••••10"));
        assert!(!masked_fits("phone", "+919876543210"));
        assert!(masked_fits("upi", "ra•••@ybl"));
        assert!(!masked_fits("upi", "rahul.sharma@ybl"));
        assert_eq!(clean_masked("bit.ly/…").as_deref(), Some("bit.ly/…"));
        assert!(clean_masked("<script>").is_none());
    }
}
