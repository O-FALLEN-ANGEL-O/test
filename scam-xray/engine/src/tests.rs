use super::*;

fn fam(r: &Report) -> &str {
    r.family.as_ref().map(|f| f.id).unwrap_or("-")
}

#[test]
fn power_cut() {
    let r = analyze("Dear Consumer your electricity power will be disconnected tonight at 9.30 pm because your previous month bill was not update. Please immediately contact our electricity officer 9876543210. Thank you", "");
    assert_eq!(fam(&r), "power_cut", "{r:#?}");
    assert_eq!(r.verdict, "scam");
    assert!(r.indicators.iter().any(|i| i.kind == "phone" && i.key == "+919876543210"));
}

#[test]
fn real_otp_is_clear() {
    let r = analyze("482913 is your OTP for transaction of Rs 1,250.00 at AMAZON on HDFC Bank card ending 1234. Valid for 10 mins. Do not share it with anyone.", "AX-HDFCBK-T");
    assert_eq!(r.verdict, "clear", "{r:#?}");
    assert!(r.indicators.iter().all(|i| i.kind != "phone"), "{:#?}", r.indicators);
    assert!(!r.positives.is_empty());
}

#[test]
fn kyc_link() {
    let r = analyze("Dear SBI user, your YONO account will be blocked today. Please update your PAN card immediately: https://sbi-kyc-update.xyz/login", "");
    assert_eq!(fam(&r), "kyc_block", "{r:#?}");
    assert_eq!(r.verdict, "scam");
    assert!(r.flags.iter().any(|f| f.id == "fake_site"));
}

#[test]
fn digital_arrest() {
    let r = analyze("This is Mumbai Police cyber cell. A FedEx parcel in your name with 5 passports and MDMA drugs was seized. An FIR is registered for money laundering. Join the Skype video call now and do not tell anyone or you will be arrested.", "+92 301 2345678");
    assert_eq!(fam(&r), "digital_arrest", "{r:#?}");
    assert_eq!(r.verdict, "scam");
}

#[test]
fn task_job() {
    let r = analyze("Hello! We are hiring for part time work from home. Like YouTube videos and earn Rs 3000 per day. Contact HR on WhatsApp wa.me/919812345678", "");
    assert_eq!(fam(&r), "task_job", "{r:#?}");
    assert!(r.score >= 45, "{}", r.score);
}

#[test]
fn reward_apk() {
    let r = analyze("Dear Customer, your HDFC credit card reward points worth Rs 7,850 expire today. Redeem now by installing the app: hdfc-rewards.apk", "");
    assert_eq!(fam(&r), "reward_points", "{r:#?}");
    assert_eq!(r.verdict, "scam");
}

#[test]
fn receive_pin() {
    let r = analyze("Sir I am buying your sofa on OLX. I have sent a request of Rs 15000, enter your UPI PIN to receive the money.", "");
    assert_eq!(fam(&r), "upi_collect", "{r:#?}");
}

#[test]
fn courier_fee() {
    let r = analyze("IndiaPost: Your package is held at the warehouse due to an incomplete address. Update within 24 hours or it will be returned: https://indiapost.gov-in.top/track", "");
    assert_eq!(fam(&r), "courier", "{r:#?}");
    assert!(r.flags.iter().any(|f| f.id == "fake_site"), "{r:#?}");
}

#[test]
fn official_link_ok() {
    let r = analyze("Your income tax refund of Rs 4,210 has been processed. Check status at https://www.incometax.gov.in", "");
    assert!(r.positives.iter().any(|p| p.contains("official")), "{r:#?}");
    assert_ne!(r.verdict, "scam");
}

#[test]
fn lookalike_spelling() {
    let r = analyze("Your account is suspended, login at hdfcbanl.com to restore", "");
    assert!(r.flags.iter().any(|f| f.id == "fake_site"), "{r:#?}");
}

#[test]
fn utf16_offsets() {
    let msg = "₹500 cashback! Click bit.ly/x1";
    let r = analyze(msg, "");
    let link = r.indicators.iter().find(|i| i.kind == "link").unwrap();
    let u: Vec<u16> = msg.encode_utf16().collect();
    assert_eq!(String::from_utf16(&u[link.span[0]..link.span[1]]).unwrap(), "bit.ly/x1");
}

#[test]
fn plain_message_clear() {
    let r = analyze("Hi, are we still meeting for lunch at 1? I'll book a table.", "");
    assert_eq!(r.verdict, "clear");
    assert!(r.family.is_none());
}


#[test]
fn link_notes_api() {
    let (reg, notes) = link_notes("https://secure.sbi-kyc.xyz/a?b=1").unwrap();
    assert_eq!(reg, "sbi-kyc.xyz");
    assert!(notes.iter().any(|n| n.level == "bad"));
    let (reg, notes) = link_notes("https://www.onlinesbi.sbi/").unwrap();
    assert_eq!(reg, "onlinesbi.sbi");
    assert!(notes.iter().all(|n| n.level == "ok"), "{notes:?}");
    assert_eq!(host_of("HTTP://user@Example.COM:8080/x"), "example.com");
}

#[test]
fn brand_owner_api() {
    assert_eq!(crate::brand_owner("www.sbi.co.in"), Some("SBI"));
    assert_eq!(crate::brand_owner("sbi.co.in.evil.xyz"), None);
    assert_eq!(crate::brand_owner("fonts.googleapis.com"), None);
}

#[test]
fn challan_red_light_with_carrier_label() {
    let r = analyze("Airtel Warning: SPAM | Traffic Notice: your Vehicle KA19HD8405 has been fined INR 2,000 for jumping a red light View: https://t.ly/next-generationxtf", "");
    assert_eq!(fam(&r), "challan", "{r:#?}");
    assert!(r.score >= 70, "{}", r.score);
    assert!(r.flags.iter().any(|f| f.id == "carrier_spam"));
    assert!(!r.flags.iter().any(|f| f.id == "as_brand"), "the network's label is not a disguise: {r:#?}");
}

#[test]
fn real_challan_notice_without_link_stays_low() {
    let r = analyze("Your vehicle KA01AB1234 has a pending challan. Check and pay only at echallan.parivahan.gov.in", "");
    assert_ne!(r.verdict, "scam", "{r:#?}");
}
