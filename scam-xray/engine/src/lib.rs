//! Scam X-ray engine. Reads a message and explains how the scam works, stage by stage.
//! Runs in the browser (WASM, so the message never leaves the device) and in the Worker.

mod families;
mod indicators;
mod rules;

pub use families::{Family, FAMILIES};
pub use indicators::{Indicator, Note};
use rules::{find_all, has_any, RULES};
use serde::Serialize;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Disguise,
    Hook,
    Clock,
    Ask,
    Cashout,
}

const STAGES: [(Stage, &str); 5] = [
    (Stage::Disguise, "Disguise"),
    (Stage::Hook, "Hook"),
    (Stage::Clock, "Clock"),
    (Stage::Ask, "Ask"),
    (Stage::Cashout, "Cash-out"),
];

#[derive(Serialize, Clone, Debug)]
pub struct Flag {
    pub id: String,
    pub stage: Stage,
    pub weight: u32,
    pub title: String,
    pub why: String,
    /// UTF-16 offsets into the message, ready for JavaScript.
    pub spans: Vec<[usize; 2]>,
    pub quotes: Vec<String>,
    #[serde(skip)]
    raw: Vec<(usize, usize)>,
}

#[derive(Serialize, Clone, Debug)]
pub struct PlayStep {
    pub stage: Stage,
    pub label: &'static str,
    pub text: String,
    pub evidence: Vec<String>,
    pub seen: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct IndicatorOut {
    pub kind: &'static str,
    pub value: String,
    pub key: String,
    pub masked: String,
    pub span: [usize; 2],
    pub notes: Vec<Note>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Report {
    pub score: u32,
    pub verdict: &'static str,
    pub headline: String,
    pub family: Option<Family>,
    pub flags: Vec<Flag>,
    pub indicators: Vec<IndicatorOut>,
    pub play: Vec<PlayStep>,
    pub positives: Vec<String>,
    pub sender: Vec<Note>,
}

const MAX_LEN: usize = 4000;

fn u16_at(text: &str, byte: usize) -> usize {
    text[..byte].encode_utf16().count()
}

fn quote(text: &str, (s, e): (usize, usize)) -> String {
    let q = text[s..e].trim();
    if q.chars().count() > 60 {
        let mut out: String = q.chars().take(57).collect();
        out.push('…');
        out
    } else {
        q.to_string()
    }
}

struct Ctx {
    flags: Vec<Flag>,
}

impl Ctx {
    fn has(&self, id: &str) -> bool {
        self.flags.iter().any(|f| f.id == id)
    }
    fn drop(&mut self, id: &str) {
        self.flags.retain(|f| f.id != id);
    }
    fn add(&mut self, id: &str, stage: Stage, weight: u32, title: String, why: &str, raw: Vec<(usize, usize)>) {
        if let Some(f) = self.flags.iter_mut().find(|f| f.id == id) {
            f.raw.extend(raw);
            return;
        }
        self.flags.push(Flag { id: id.into(), stage, weight, title, why: why.into(), spans: vec![], quotes: vec![], raw });
    }
}

pub fn analyze(text: &str, from: &str) -> Report {
    let mut cut = text.len().min(MAX_LEN);
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    let text = &text[..cut];
    let mut lower = text.to_ascii_lowercase(); // same byte offsets as `text`
    let from = from.trim();

    // A network's own SPAM label ("Airtel Warning: SPAM") is evidence, not part of the scam:
    // note it, then blank it so "Airtel" isn't read as the scammer's disguise.
    let carrier = rules::CARRIER_SPAM.iter().find_map(|p| lower.find(p).map(|i| (i, i + p.len())));
    if let Some((a, b)) = carrier {
        lower.replace_range(a..b, &" ".repeat(b - a));
    }
    let lower = lower;

    let mut ctx = Ctx { flags: Vec::new() };
    for r in RULES {
        let mut spans: Vec<(usize, usize)> = r.phrases.iter().flat_map(|p| find_all(&lower, p)).collect();
        if spans.is_empty() {
            continue;
        }
        spans.sort();
        // keep the longest match where phrases overlap ("account will be blocked" vs "will be blocked")
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for s in spans {
            if let Some(last) = merged.last_mut() {
                if s.0 < last.1 {
                    last.1 = last.1.max(s.1);
                    continue;
                }
            }
            merged.push(s);
        }
        ctx.add(r.id, r.stage, r.weight, r.title.into(), r.why, merged);
    }

    if let Some(span) = carrier {
        ctx.add("carrier_spam", Stage::Disguise, 25, "Your phone network already marked it as spam".into(), "Airtel, Jio and Vi add a SPAM warning when many people have reported the sender. Believe it.", vec![span]);
    }

    let inds = indicators::extract(text);
    let any = |kind: &str, tag: &str| inds.iter().filter(|i| i.kind == kind && i.tags.contains(&tag)).map(|i| i.span).collect::<Vec<_>>();
    let links: Vec<_> = inds.iter().filter(|i| i.kind == "link").collect();
    let phones: Vec<_> = inds.iter().filter(|i| i.kind == "phone").collect();
    let mut positives = Vec::new();
    let mut sender = Vec::new();

    let disguised = ctx.has("as_bank") || ctx.has("as_gov") || ctx.has("as_courier") || has_any(&lower, rules::CARE);
    let hooked = ctx.flags.iter().any(|f| f.stage == Stage::Hook);

    // ----- context rules -----
    let from_digits: String = from.chars().filter(|c| c.is_ascii_digit()).collect();
    let from_is_number = from_digits.len() >= 10 && from.chars().all(|c| c.is_ascii_digit() || " +-()".contains(c));
    if phones.is_empty() && links.iter().all(|l| !l.tags.contains(&"chat")) && !from_is_number {
        ctx.drop("ask_call");
    }
    if links.is_empty() {
        ctx.drop("ask_tap");
    }
    if ctx.has("ask_otp") && has_any(&lower, rules::OTP_SAFE) && links.is_empty() && phones.is_empty() && !ctx.has("ask_secret") {
        ctx.drop("ask_otp");
        positives.push("Reads like a normal OTP message: it tells you not to share the code. Still, never read an OTP out to anyone.".to_string());
    }
    let receive_pin = has_any(&lower, rules::RECEIVE) && has_any(&lower, rules::PIN_OR_QR);
    if receive_pin {
        if let Some(f) = ctx.flags.iter_mut().find(|f| f.id == "ask_receive_pin") {
            f.weight = 34;
        }
    } else {
        ctx.drop("ask_receive_pin");
    }

    // ----- indicator rules -----
    let apk = any("link", "apk");
    if !apk.is_empty() {
        ctx.add("apk", Stage::Ask, 32, "Sends an app file (APK)".into(), "Apps from links can read your SMS and OTPs and control your phone. Install only from the Play Store.", apk);
    }
    for l in links.iter().filter(|l| l.tags.contains(&"lookalike")) {
        ctx.add("fake_site", Stage::Disguise, 35, format!("Fake website: {}", l.masked), "The address borrows a real name but belongs to someone else. This is where your details would go.", vec![l.span]);
    }
    let odd: Vec<_> = links.iter().filter(|l| l.tags.contains(&"ip") || l.tags.contains(&"puny")).map(|l| l.span).collect();
    if !odd.is_empty() {
        ctx.add("odd_address", Stage::Disguise, 25, "Disguised web address".into(), "Number-only or look-alike-letter addresses are used to hide who owns the site.", odd);
    }
    let tld = any("link", "risky_tld");
    if !tld.is_empty() {
        ctx.add("cheap_domain", Stage::Disguise, 8, "Cheap throw-away web address".into(), "Scam sites use cheap endings like .xyz or .top and drop them after a few days.", tld);
    }
    let short = any("link", "short");
    if !short.is_empty() {
        ctx.add("short_link", Stage::Ask, 10, "Hides the real link".into(), "A shortened link hides the real address until you've already opened it.", short);
    }
    let unknown = any("link", "unknown");
    if !unknown.is_empty() && (hooked || disguised) {
        ctx.add("unknown_site", Stage::Ask, 6, "Link to an unknown website".into(), "Banks and offices link only to their own sites. Type the address yourself instead.", unknown);
    }
    let chat = any("link", "chat");
    if !chat.is_empty() {
        ctx.add("to_chat", Stage::Ask, 6, "Moves you to WhatsApp or Telegram".into(), "Private chats have no sender checks, so the scam can go on without interruption.", chat);
    }
    for l in links.iter().filter(|l| l.tags.contains(&"official")) {
        positives.push(format!("The link goes to {}, an official website.", l.masked));
    }
    let foreign = any("phone", "foreign");
    if !foreign.is_empty() {
        ctx.add("foreign_number", Stage::Disguise, 18, "Foreign phone number".into(), "Indian banks, police and offices don't call or message from foreign numbers.", foreign);
    }
    let mobiles = any("phone", "mobile");
    if !mobiles.is_empty() && disguised {
        ctx.add("mobile_official", Stage::Disguise, 18, "An 'office' on a personal mobile number".into(), "Banks, boards and police don't ask you to call someone's private mobile.", mobiles.clone());
    }
    let upis = any("upi", "upi");
    if !upis.is_empty() && (ctx.has("ask_pay") || hooked) {
        ctx.add("pay_upi", Stage::Ask, 16, "Asks you to pay a personal UPI ID".into(), "Fees, fines and duties are never paid to a person's UPI ID.", upis);
    }
    let free = any("email", "free_mail");
    if !free.is_empty() && disguised {
        ctx.add("free_mail", Stage::Disguise, 12, "An 'office' using a free email".into(), "Banks and departments write from their own domain, not Gmail or Yahoo.", free);
    }

    // ----- sender field -----
    if !from.is_empty() {
        let up = from.to_ascii_uppercase();
        let parts: Vec<&str> = up.split('-').collect();
        let header = parts.len() >= 2
            && parts[0].len() == 2
            && parts[0].chars().all(|c| c.is_ascii_alphabetic())
            && (3..=9).contains(&parts[1].len())
            && parts[1].chars().all(|c| c.is_ascii_alphanumeric());
        if header {
            let suffix = parts.get(2).copied().unwrap_or("");
            let kind = match suffix {
                "S" => " marked -S (service)",
                "T" => " marked -T (transaction)",
                "G" => " marked -G (government)",
                "P" => " marked -P (promotional)",
                _ => "",
            };
            sender.push(Note { level: "ok", text: format!("{from} is a registered SMS sender ID{kind}. These are hard to fake on SMS, but anyone can copy the name on WhatsApp.") });
            if suffix == "P" && ctx.has("threat_block") {
                sender.push(Note { level: "warn", text: "Account warnings never come from promotional (-P) senders.".into() });
            }
        } else if from_is_number {
            let foreign_from = from.trim_start().starts_with('+') && !from_digits.starts_with("91");
            if foreign_from {
                sender.push(Note { level: "bad", text: "Sent from a foreign number.".into() });
                ctx.add("foreign_number", Stage::Disguise, 18, "Foreign phone number".into(), "Indian banks, police and offices don't call or message from foreign numbers.", vec![]);
            } else {
                sender.push(Note { level: "warn", text: "Sent from an ordinary mobile number, not a registered sender ID.".into() });
                if disguised {
                    ctx.add("mobile_official", Stage::Disguise, 18, "An 'office' on a personal mobile number".into(), "Banks, boards and police send SMS from registered sender IDs, not from personal numbers.", vec![]);
                }
            }
        } else if from.contains('@') {
            let dom = from.rsplit('@').next().unwrap_or("").to_ascii_lowercase();
            if ["gmail.com", "yahoo.com", "yahoo.in", "outlook.com", "hotmail.com", "rediffmail.com"].contains(&dom.as_str()) {
                sender.push(Note { level: "warn", text: format!("Sent from a free {dom} address.") });
                if disguised {
                    ctx.add("free_mail", Stage::Disguise, 12, "An 'office' using a free email".into(), "Banks and departments write from their own domain, not Gmail or Yahoo.", vec![]);
                }
            }
        }
    }

    // ----- score -----
    let stage_on = |s: Stage, c: &Ctx| c.flags.iter().any(|f| f.stage == s && f.weight > 0);
    let mut score: u32 = ctx.flags.iter().map(|f| f.weight).sum();
    if stage_on(Stage::Disguise, &ctx) && stage_on(Stage::Hook, &ctx) && stage_on(Stage::Ask, &ctx) {
        score += 12;
    }
    if stage_on(Stage::Hook, &ctx) && stage_on(Stage::Clock, &ctx) {
        score += 6;
    }
    if stage_on(Stage::Hook, &ctx) && stage_on(Stage::Ask, &ctx) {
        score += 8;
    }
    let score = score.min(100);

    // ----- family -----
    let has = |id: &str| ctx.has(id);
    let remote = has_any(&lower, &["anydesk", "any desk", "teamviewer", "team viewer", "quicksupport", "quick support", "rustdesk", "screen share", "screen sharing", "share your screen"]);
    let family_id: Option<&str> = if score < 20 {
        None
    } else if has("sextortion") {
        Some("sextortion")
    } else if has("threat_legal") && (has("as_gov") || has("as_courier")) || lower.contains("digital arrest") {
        Some("digital_arrest")
    } else if receive_pin {
        Some("upi_collect")
    } else if has_any(&lower, rules::MISTAKE) {
        Some("wrong_transfer")
    } else if remote {
        Some("remote_access")
    } else if has_any(&lower, rules::POWER) && (has("threat_block") || has("ask_call")) {
        Some("power_cut")
    } else if has_any(&lower, rules::CHALLAN) {
        Some("challan")
    } else if lower.contains("reward point") || (lower.contains("points") && lower.contains("redeem")) {
        Some("reward_points")
    } else if has("bait_job") {
        Some("task_job")
    } else if has("bait_invest") {
        Some("investment")
    } else if has("bait_loan") {
        Some("loan_app")
    } else if has("threat_block") && (has("as_bank") || lower.contains("kyc") || lower.contains("pan") || lower.contains("sim")) {
        Some("kyc_block")
    } else if has("as_courier") && (!links.is_empty() || has("ask_pay") || lower.contains("address")) {
        Some("courier")
    } else if has("bait_prize") {
        Some("lottery")
    } else if has("ask_otp") {
        Some("otp_theft")
    } else if has_any(&lower, rules::CARE) && !mobiles.is_empty() {
        Some("fake_care")
    } else {
        None
    };
    let family = family_id.and_then(families::get).copied();

    // ----- finish flags: offsets for JS, quotes -----
    let mut flags = ctx.flags;
    flags.retain(|f| f.weight > 0);
    for f in &mut flags {
        f.raw.sort();
        f.raw.dedup();
        f.spans = f.raw.iter().map(|&(s, e)| [u16_at(text, s), u16_at(text, e)]).collect();
        let mut qs: Vec<String> = Vec::new();
        for &r in &f.raw {
            let q = quote(text, r);
            if !qs.iter().any(|x| x.eq_ignore_ascii_case(&q)) {
                qs.push(q);
            }
        }
        f.quotes = qs;
    }
    flags.sort_by(|a, b| a.stage.cmp(&b.stage).then(b.weight.cmp(&a.weight)));

    let play = STAGES
        .iter()
        .enumerate()
        .map(|(i, (stage, label))| {
            let mut evidence: Vec<String> = Vec::new();
            for f in flags.iter().filter(|f| f.stage == *stage) {
                for q in &f.quotes {
                    if evidence.len() < 3 && !evidence.iter().any(|x| x.eq_ignore_ascii_case(q)) {
                        evidence.push(q.clone());
                    }
                }
            }
            let seen = flags.iter().any(|f| f.stage == *stage);
            let text = match (&family, *stage) {
                (Some(fam), _) => fam.play[i].to_string(),
                (None, Stage::Cashout) => "Your money, your OTP or your account login.".to_string(),
                (None, _) => flags.iter().find(|f| f.stage == *stage).map(|f| f.title.clone()).unwrap_or_else(|| "Nothing in this message.".to_string()),
            };
            PlayStep { stage: *stage, label, text, evidence, seen }
        })
        .collect();

    let verdict = match score {
        0..=19 => "clear",
        20..=44 => "suspicious",
        45..=69 => "likely",
        _ => "scam",
    };
    let headline = match (verdict, &family) {
        ("scam", Some(f)) => format!("{} scam", f.name),
        ("scam", None) => "This has every part of a scam".to_string(),
        ("likely", Some(f)) => format!("Likely scam: {}", f.name),
        ("likely", None) => "Very likely a scam".to_string(),
        ("suspicious", _) => "Some warning signs. Check before you act".to_string(),
        _ => "No known scam pattern found".to_string(),
    };

    let indicators = inds
        .into_iter()
        .map(|i| IndicatorOut { kind: i.kind, value: i.value, key: i.key, masked: i.masked, span: [u16_at(text, i.span.0), u16_at(text, i.span.1)], notes: i.notes })
        .collect();

    Report { score, verdict, headline, family, flags, indicators, play, positives, sender }
}

#[cfg(feature = "wasm")]
mod wasm {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn analyze_json(text: &str, from: &str) -> String {
        serde_json::to_string(&crate::analyze(text, from)).unwrap_or_else(|_| "{}".into())
    }

    #[wasm_bindgen]
    pub fn families_json() -> String {
        serde_json::to_string(crate::FAMILIES).unwrap_or_else(|_| "[]".into())
    }
}

#[cfg(test)]
mod tests;

/// Checks one web address on its own (used by the Worker's link investigation).
/// Returns the notes the engine would show for it, or None if it isn't a link.
pub fn link_notes(url: &str) -> Option<(String, Vec<Note>)> {
    indicators::check_link(url, (0, url.len())).map(|i| (indicators::registrable(&host_of(url)), i.notes))
}

/// Host part of a URL, lowercased, without credentials or port.
pub fn host_of(url: &str) -> String {
    let l = url.trim().to_ascii_lowercase();
    let rest = l.split_once("://").map(|(_, r)| r).unwrap_or(&l);
    let hp = rest.split(['/', '?', '#']).next().unwrap_or("");
    hp.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("").trim_end_matches('.').to_string()
}

pub fn registrable_domain(host: &str) -> String {
    indicators::registrable(host)
}

/// The brand that officially owns `host` (e.g. "SBI" for sbi.co.in), if any.
pub fn brand_owner(host: &str) -> Option<&'static str> {
    indicators::brand_owner(host)
}
