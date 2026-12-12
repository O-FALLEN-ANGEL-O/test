//! Phrase rules. Each rule belongs to one stage of a scam ("the play").
//! Matching is case-insensitive and respects word edges, so "pay" does not fire on "paytm".

use crate::Stage;

pub struct Rule {
    pub id: &'static str,
    pub stage: Stage,
    pub weight: u32,
    pub title: &'static str,
    pub why: &'static str,
    pub phrases: &'static [&'static str],
}

pub const RULES: &[Rule] = &[
    // ---------- Disguise: who they pretend to be ----------
    Rule {
        id: "as_bank",
        stage: Stage::Disguise,
        weight: 6,
        title: "Claims to be a bank or payment app",
        why: "Most fraud messages borrow a bank's or UPI app's name, because people trust it.",
        phrases: &[
            "sbi", "state bank", "hdfc", "icici", "axis bank", "kotak", "pnb", "punjab national",
            "bank of baroda", "canara bank", "union bank", "yes bank", "indusind", "idfc", "paytm",
            "phonepe", "phone pe", "google pay", "gpay", "bhim", "npci", "rbi", "reserve bank",
            "credit card", "debit card", "your bank", "bank account", "a/c", "netbanking", "net banking",
        ],
    },
    Rule {
        id: "as_gov",
        stage: Stage::Disguise,
        weight: 8,
        title: "Claims to be police or a government office",
        why: "Fear of officials makes people obey fast and skip checking.",
        phrases: &[
            "income tax", "it department", "cbi", "police", "cyber cell", "cyber crime department", "trai",
            "customs", "narcotics", "ncb", "enforcement directorate", "mumbai police", "delhi police",
            "crime branch", "court", "uidai", "aadhaar", "aadhar", "pan card", "epfo", "electricity board",
            "electricity department", "electricity office", "electricity officer", "bescom", "mescom", "hescom", "gescom", "msedcl", "tneb", "tangedco",
            "bses", "rto", "parivahan", "e-challan", "echallan", "traffic police", "traffic notice", "traffic department",
            "transport department", "mparivahan", "vahan", "fastag", "dot ", "department of telecom",
            "government of india", "govt of india", "ministry",
        ],
    },
    Rule {
        id: "as_courier",
        stage: Stage::Disguise,
        weight: 6,
        title: "Claims to be a courier or India Post",
        why: "Everyone is waiting for some parcel, so a 'delivery problem' feels believable.",
        phrases: &[
            "fedex", "dhl", "blue dart", "bluedart", "dtdc", "india post", "indiapost", "speed post",
            "courier", "parcel", "package", "shipment", "consignment",
        ],
    },
    Rule {
        id: "as_brand",
        stage: Stage::Disguise,
        weight: 4,
        title: "Uses a big brand's name",
        why: "A familiar logo or name lowers your guard.",
        phrases: &[
            "amazon", "flipkart", "meesho", "jio", "airtel", "vodafone", "kbc", "kaun banega crorepati",
            "whatsapp support", "hr team", "hr manager", "contact hr", "hr department", "hr executive", "hiring manager", "recruiter", "customer care", "customer support",
        ],
    },
    // ---------- Hook: the bait or the threat ----------
    Rule {
        id: "threat_block",
        stage: Stage::Hook,
        weight: 20,
        title: "Threatens to block or cut something",
        why: "A threat to your account, SIM or power is meant to make you panic instead of think.",
        phrases: &[
            "will be blocked", "has been blocked", "account blocked", "account will be", "be suspended",
            "suspended", "deactivated", "will be deactivated", "be closed", "kyc expired", "kyc pending",
            "kyc update", "update your kyc", "update kyc", "complete your kyc", "kyc not updated",
            "pan not linked", "pan card not updated", "pan is not updated", "sim will be blocked", "will be disconnected",
            "be disconnected", "disconnected", "power will be cut", "electricity will be", "will be cut",
            "service will be stopped", "band ho jayega", "band kar diya jayega", "frozen", "freeze",
        ],
    },
    Rule {
        id: "threat_legal",
        stage: Stage::Hook,
        weight: 26,
        title: "Threatens arrest or a police case",
        why: "Fake legal threats are the core of 'digital arrest' fraud. Real police do not arrest anyone on a call.",
        phrases: &[
            "arrest", "arrested", "arrest warrant", "warrant", "fir", "case registered", "case has been registered",
            "money laundering", "illegal", "drugs", "mdma", "narcotic", "contraband", "digital arrest",
            "non-bailable", "legal action", "strict action", "investigation", "under surveillance",
            "skype call", "video call", "do not tell anyone", "don't tell anyone", "do not inform",
            "do not disconnect", "national security",
        ],
    },
    Rule {
        id: "bait_prize",
        stage: Stage::Hook,
        weight: 18,
        title: "Promises a prize or free money",
        why: "You cannot win a contest you never entered.",
        phrases: &[
            "congratulations", "congrats", "you have won", "you won", "winner", "lottery", "lucky draw",
            "lucky winner", "jackpot", "prize", "cash prize", "kbc", "gift voucher", "free gift",
            "reward points", "reward point", "redeem", "cashback of", "inaam", "lottery lagi",
        ],
    },
    Rule {
        id: "bait_fine",
        stage: Stage::Hook,
        weight: 22,
        title: "Says you owe a traffic fine",
        why: "Real fines show up on echallan.parivahan.gov.in under your vehicle number. A text with a link to 'view' or 'pay' a fine is the fake e-challan trick.",
        phrases: &[
            "has been fined", "been fined", "fined inr", "fined rs", "fined ₹", "fine of", "penalty of", "pending challan",
            "unpaid challan", "challan pending", "challan issued", "challan has been", "unpaid fine", "pending fine",
            "red light", "signal jump", "jumping a red", "jumped a red", "over speeding", "overspeeding", "over-speeding",
            "without helmet", "no helmet", "without seat belt", "traffic violation", "traffic offence", "traffic offense",
        ],
    },
    Rule {
        id: "bait_job",
        stage: Stage::Hook,
        weight: 30,
        title: "Offers easy part-time money",
        why: "'Like videos, earn daily' is the opening of the task scam. Real jobs don't pay for likes.",
        phrases: &[
            "part time", "part-time", "work from home", "daily income", "daily salary", "earn rs", "earn ₹",
            "earn upto", "earn up to", "per day", "per task", "like youtube", "youtube videos", "subscribe youtube",
            "rate hotels", "hotel reviews", "google reviews", "google maps review", "simple task", "simple tasks",
            "prepaid task", "merchant task", "daily payout", "home based job", "salary per day",
        ],
    },
    Rule {
        id: "bait_invest",
        stage: Stage::Hook,
        weight: 28,
        title: "Promises sure-shot returns",
        why: "No one can guarantee market returns. Fake 'VIP groups' show fake profits to pull in more money.",
        phrases: &[
            "guaranteed returns", "guaranteed return", "guaranteed profit", "assured returns", "double your money",
            "stock tips", "ipo allotment", "institutional account", "trading group", "vip group", "stock market group",
            "profit daily", "daily profit", "crypto", "usdt", "bitcoin", "forex", "monthly returns", "high returns",
            "sebi registered", "100% profit", "returns per month",
        ],
    },
    Rule {
        id: "bait_refund",
        stage: Stage::Hook,
        weight: 14,
        title: "Talks about a refund or money sent by mistake",
        why: "A 'refund' or 'wrong transfer' story is used to make you pay or approve a request.",
        phrases: &[
            "refund", "tax refund", "income tax refund", "excess payment", "sent by mistake", "send by mistake",
            "by mistake", "wrongly transferred", "wrong transfer", "credited by mistake", "galti se",
            "please return", "send it back", "return the money", "return my money",
        ],
    },
    Rule {
        id: "bait_loan",
        stage: Stage::Hook,
        weight: 16,
        title: "Offers an instant loan",
        why: "Illegal loan apps lure with 'no CIBIL, no documents' and then harass for huge fees.",
        phrases: &[
            "pre-approved loan", "pre approved loan", "preapproved loan", "instant loan", "loan approved",
            "loan sanctioned", "no cibil", "without cibil", "without documents", "no documents required",
        ],
    },
    Rule {
        id: "sextortion",
        stage: Stage::Hook,
        weight: 30,
        title: "Blackmail with a private video",
        why: "Blackmailers count on shame. Paying only brings more demands.",
        phrases: &[
            "your video", "private video", "intimate video", "nude", "obscene video", "will go viral",
            "make it viral", "send to your contacts", "upload your video",
        ],
    },
    // ---------- Clock: the hurry ----------
    Rule {
        id: "urgency",
        stage: Stage::Clock,
        weight: 12,
        title: "Rushes you",
        why: "A deadline stops you from asking someone or checking the real website.",
        phrases: &[
            "immediately", "urgent", "urgently", "within 24 hours", "within 24 hrs", "within 2 hours", "within 1 hour",
            "within 30 minutes", "in 30 minutes", "today itself", "today", "tonight", "last date", "last day",
            "last chance", "expires today", "expire today", "expiring today", "will expire", "expires", "expiring",
            "act now", "final notice", "final warning", "final reminder", "asap", "right now", "at 9.30 pm",
            "at 9:30 pm", "at 10.30 pm", "at 10:30 pm", "turant", "aaj raat", "only few hours",
        ],
    },
    // ---------- Ask: the action they need from you ----------
    Rule {
        id: "ask_otp",
        stage: Stage::Ask,
        weight: 22,
        title: "Wants your OTP",
        why: "An OTP is your signature. Whoever has it can approve a payment or log in as you.",
        phrases: &[
            "otp", "one time password", "one-time password", "verification code", "share the code",
            "6 digit code", "6-digit code", "code you received",
        ],
    },
    Rule {
        id: "ask_secret",
        stage: Stage::Ask,
        weight: 32,
        title: "Asks for your PIN, CVV or password",
        why: "No real bank, app or officer ever needs these. Typing them gives away your money.",
        phrases: &[
            "upi pin", "enter pin", "enter your pin", "enter the pin", "mpin", "atm pin", "cvv",
            "card number", "expiry date", "net banking password", "netbanking password", "login password",
            "card details", "bank details",
        ],
    },
    Rule {
        id: "ask_install",
        stage: Stage::Ask,
        weight: 30,
        title: "Asks you to install an app or share your screen",
        why: "Remote-access and APK apps let them read your OTPs and use your bank app.",
        phrases: &[
            "anydesk", "any desk", "teamviewer", "team viewer", "quicksupport", "quick support", "rustdesk",
            "screen share", "screen sharing", "share your screen", "download the app", "download this app",
            "install the app", "install this app", "install app", "apk",
        ],
    },
    Rule {
        id: "ask_pay",
        stage: Stage::Ask,
        weight: 14,
        title: "Asks you to pay something",
        why: "A fee before you get something is the oldest trick there is.",
        phrases: &[
            "processing fee", "registration fee", "verification fee", "clearance fee", "customs duty",
            "security deposit", "advance payment", "pay rs", "pay ₹", "pay now", "pay the", "small fee",
            "nominal fee", "transfer the amount", "transfer money", "deposit", "gst charges", "tax to release",
            "safe account", "rbi account", "verification account",
        ],
    },
    Rule {
        id: "ask_tap",
        stage: Stage::Ask,
        weight: 6,
        title: "Pushes you to tap a link",
        why: "The link is the trap. Type the real website yourself, or open the official app, instead.",
        phrases: &[
            "click", "click here", "tap here", "click the link", "click on the link", "visit", "open the link",
            "click below", "link below", "follow the link", "view:", "view here", "view details", "view challan",
            "check here", "pay here", "pay online", "details:",
        ],
    },
    Rule {
        id: "ask_call",
        stage: Stage::Ask,
        weight: 6,
        title: "Wants you to call or message them",
        why: "On a call they can pressure you live, away from your bank's real helpline.",
        phrases: &[
            "call", "call us", "call on", "call immediately", "contact", "contact us", "whatsapp", "dial",
            "reach us", "message us", "helpline", "officer",
        ],
    },
    Rule {
        id: "ask_receive_pin",
        stage: Stage::Ask,
        weight: 0, // scored in lib.rs only when combined with "receive"
        title: "Asks you to enter a PIN or scan a QR to receive money",
        why: "You never enter a UPI PIN or scan a QR code to receive money. The PIN is only for paying.",
        phrases: &[
            "to receive", "receive the money", "receive money", "receive payment", "receive the amount",
            "accept the request", "approve the request", "scan the qr", "scan qr", "scan this qr", "qr code",
        ],
    },
];

/// Phrases that suggest a normal OTP SMS rather than an OTP request.
pub const OTP_SAFE: &[&str] = &["do not share", "don't share", "never share", "dont share", "not share"];

/// Words that mark a power-board message.
pub const POWER: &[&str] = &[
    "electricity", "bijli", "power will", "power cut", "power supply", "bescom", "mescom", "hescom", "gescom",
    "cesc", "msedcl", "tneb", "tangedco", "bses", "tata power", "adani electricity", "light bill", "current bill",
    "eb bill", "electricity bill", "electricity connection",
];

pub const CHALLAN: &[&str] = &[
    "challan", "traffic fine", "traffic violation", "parivahan", "rto", "e-challan", "echallan", "traffic notice",
    "red light", "your vehicle", "been fined", "overspeeding", "over speeding",
];

/// Spam labels that Indian networks put in front of messages from reported senders.
pub const CARRIER_SPAM: &[&str] = &[
    "airtel warning: spam", "airtel warning : spam", "airtel warning:spam", "airtel warning", "jio warning: spam",
    "vi warning: spam", "suspected spam", "warning: spam", "spam alert", "likely spam",
];
pub const CARE: &[&str] = &["customer care", "customer support", "helpline", "toll free", "support team"];
pub const RECEIVE: &[&str] = &["to receive", "receive the money", "receive money", "receive payment", "receive the amount"];
pub const PIN_OR_QR: &[&str] = &["pin", "scan", "qr", "approve", "accept the request"];
pub const MISTAKE: &[&str] = &["by mistake", "wrongly transferred", "wrong transfer", "galti se", "send it back", "return the money", "please return"];

/// Find every occurrence of `phrase` in `hay` (both already ASCII-lowercased), honouring word edges.
/// A trailing plural "s" is accepted ("prize" matches "prizes").
pub fn find_all(hay: &str, phrase: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if phrase.is_empty() {
        return out;
    }
    let hb = hay.as_bytes();
    let pb = phrase.as_bytes();
    let starts_word = pb[0].is_ascii_alphanumeric();
    let ends_word = pb[pb.len() - 1].is_ascii_alphanumeric();
    let mut from = 0;
    while let Some(rel) = hay[from..].find(phrase) {
        let s = from + rel;
        let mut e = s + phrase.len();
        let left_ok = !starts_word || s == 0 || !hb[s - 1].is_ascii_alphanumeric();
        if e < hb.len() && hb[e] == b's' && ends_word && (e + 1 == hb.len() || !hb[e + 1].is_ascii_alphanumeric()) {
            e += 1;
        }
        let right_ok = !ends_word || e == hb.len() || !hb[e].is_ascii_alphanumeric();
        if left_ok && right_ok {
            out.push((s, e));
        }
        from = s + phrase.len().max(1);
        while from < hay.len() && !hay.is_char_boundary(from) {
            from += 1;
        }
        if from >= hay.len() {
            break;
        }
    }
    out
}

pub fn has_any(hay: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|p| !find_all(hay, p).is_empty())
}
