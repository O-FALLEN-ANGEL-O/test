//! Known scam families. Each one tells the whole play in five stages, plus the plain truth.

use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug)]
pub struct Family {
    pub id: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    /// disguise, hook, clock, ask, cashout
    pub play: [&'static str; 5],
    pub truth: &'static str,
}

pub const FAMILIES: &[Family] = &[
    Family {
        id: "digital_arrest",
        name: "Digital arrest",
        line: "Fake police, CBI or customs say you're under investigation and keep you on a video call until you pay.",
        play: [
            "Poses as police, CBI, customs, TRAI or a courier company, sometimes in uniform on video.",
            "Says a parcel, SIM or bank account in your name is linked to drugs or money laundering.",
            "Keeps you on a video call for hours and orders you not to tell anyone.",
            "Asks you to move your savings to a 'safe' or 'verification' account to prove you are innocent.",
            "The money is split across mule accounts and withdrawn within minutes.",
        ],
        truth: "There is no such thing as a 'digital arrest'. Police don't question or arrest anyone over a video call, and no agency asks you to transfer money to check it.",
    },
    Family {
        id: "kyc_block",
        name: "KYC / account block",
        line: "Says your bank account, card or SIM will be blocked unless you 'update KYC' through a link or call.",
        play: [
            "Poses as your bank, a UPI app or your mobile operator.",
            "Says your account, card or SIM will be blocked because KYC or PAN isn't updated.",
            "Gives a deadline: today, 24 hours, tonight.",
            "Sends a link or number to 'update KYC' that asks for card details, OTP or net-banking password.",
            "They log in as you and empty the account.",
        ],
        truth: "Banks don't block accounts through SMS links. KYC is updated in your bank's own app or at the branch.",
    },
    Family {
        id: "power_cut",
        name: "Electricity disconnection",
        line: "Says your power will be cut tonight and asks you to call an 'electricity officer' on a mobile number.",
        play: [
            "Poses as your electricity board (BESCOM, MSEDCL, TNEB, BSES ...).",
            "Says your power will be cut because last month's bill 'was not updated'.",
            "Names an exact time, usually 9:30 pm tonight.",
            "The 'officer' on a mobile number asks you to install a support app or pay a small amount by link.",
            "With access to your screen, they read your OTPs and drain your account.",
        ],
        truth: "Electricity boards don't ask you to call a personal mobile number. Check your dues on the board's own website or app.",
    },
    Family {
        id: "courier",
        name: "Parcel / customs fee",
        line: "Says a parcel is held for a tiny fee or a wrong address, and sends a link to pay.",
        play: [
            "Poses as India Post, FedEx, DHL, Blue Dart or a customs office.",
            "Says your parcel is held: failed delivery, wrong address or customs duty due.",
            "Says it will be returned within hours.",
            "Sends a link to pay ₹25-₹50 or 'update the address'.",
            "The page steals your card details, then bigger amounts are charged.",
        ],
        truth: "Couriers don't hold parcels for small fees paid through SMS links. Track only with the number from the real seller's website.",
    },
    Family {
        id: "reward_points",
        name: "Reward points expiring",
        line: "Says your card's reward points are about to expire and sends a link or app to 'redeem' them.",
        play: [
            "Poses as your credit card bank.",
            "Says reward points worth thousands of rupees are waiting for you.",
            "Says they expire today.",
            "A link or APK asks for card number, expiry and CVV, or installs an app that reads your SMS.",
            "The card is charged and OTPs are forwarded to them.",
        ],
        truth: "Points can only be redeemed inside your bank's own app or website. Banks never send APK files.",
    },
    Family {
        id: "challan",
        name: "Fake traffic e-challan",
        line: "Says you have an unpaid traffic fine and sends a link or APK made to look like Parivahan.",
        play: [
            "Poses as the traffic police, RTO or Parivahan.",
            "Says you have an unpaid traffic fine.",
            "Threatens a court case or licence suspension if not paid quickly.",
            "Sends an APK or look-alike link to 'pay the challan'.",
            "The app reads your OTP messages and takes over your bank and WhatsApp.",
        ],
        truth: "Pay challans only on echallan.parivahan.gov.in or your state police website. Fines are never sent as APK files.",
    },
    Family {
        id: "task_job",
        name: "Task job",
        line: "Offers easy money for liking videos or rating hotels, then asks you to pay for 'prepaid tasks'.",
        play: [
            "Poses as an HR recruiter or a marketing company.",
            "Offers ₹2,000-₹8,000 a day for liking videos, following pages or rating hotels.",
            "Pays small amounts at first so you trust them, then moves you to Telegram.",
            "Asks you to pay for 'prepaid' or 'merchant' tasks to earn bigger commission.",
            "Your 'earnings' grow on a fake dashboard but can't be withdrawn without more fees.",
        ],
        truth: "Real jobs never ask you to pay to work or to 'unlock' your earnings.",
    },
    Family {
        id: "investment",
        name: "Stock / crypto tips group",
        line: "Invites you to a 'VIP' trading group with guaranteed returns and a private trading app.",
        play: [
            "Poses as a famous investor, adviser or brokerage, often with fake SEBI registration.",
            "Promises guaranteed or very high returns, IPO allotments or 'institutional accounts'.",
            "Shows screenshots of other members' profits to make you hurry.",
            "Asks you to install their app and deposit money into accounts they give you.",
            "The app shows fake profits; withdrawals are blocked by new 'taxes' and fees.",
        ],
        truth: "No one can guarantee stock market returns. Check advisers on sebi.gov.in; real brokers never take deposits into personal or random company accounts.",
    },
    Family {
        id: "upi_collect",
        name: "Pay to receive",
        line: "Offers you money but sends a UPI request or QR code that actually takes money from you.",
        play: [
            "Poses as a buyer for your OLX item, a refund desk or a cashback offer.",
            "Says they want to send you money.",
            "Acts rushed and keeps asking if you've done it yet.",
            "Sends a collect request or QR code and asks you to approve it or enter your UPI PIN 'to receive'.",
            "Entering the PIN sends money out of your account.",
        ],
        truth: "You never need to enter your UPI PIN or scan a QR code to receive money. The PIN is only for paying.",
    },
    Family {
        id: "wrong_transfer",
        name: "Sent by mistake",
        line: "Says they sent you money by mistake and begs you to send it back.",
        play: [
            "Poses as a stranger, or as a relative using a new number.",
            "Says they sent you money by mistake, often with a fake 'credited' SMS.",
            "Says it's for a hospital bill or rent and they need it back now.",
            "Asks you to send it to their number, or to approve a request.",
            "No money was ever sent; you pay them.",
        ],
        truth: "Check the balance in your bank app, not the SMS. If money really came by mistake, the sender's bank reverses it.",
    },
    Family {
        id: "lottery",
        name: "Prize / lottery / KBC",
        line: "Says you won a prize and must pay a fee to release it.",
        play: [
            "Poses as KBC, a brand's lucky draw or a lottery office.",
            "Says you won a car, cash or gadgets.",
            "Says the prize lapses unless claimed today.",
            "Asks for a processing fee, GST or registration charge first.",
            "The fees never end; the prize doesn't exist.",
        ],
        truth: "You can't win a contest you never entered. Real prizes never need a fee first.",
    },
    Family {
        id: "loan_app",
        name: "Instant loan app",
        line: "Offers a no-check loan through an app that later harasses you and your contacts.",
        play: [
            "Poses as a lender or fintech app.",
            "Offers an instant loan with no CIBIL check or documents.",
            "Says the offer is only valid for a few hours.",
            "Asks you to install an app that wants your contacts, photos and SMS.",
            "Charges huge fees, then threatens you and messages your contacts with edited photos.",
        ],
        truth: "Check any lending app against your bank's own app or RBI's list before installing. Real lenders don't need your contacts or photos.",
    },
    Family {
        id: "remote_access",
        name: "Screen-share 'helpdesk'",
        line: "A fake helpdesk asks you to install AnyDesk or share your screen to fix a problem.",
        play: [
            "Poses as customer care for a bank, app or delivery company.",
            "Offers to fix a refund, a failed payment or a blocked account.",
            "Says it must be done now, while they're on the line.",
            "Asks you to install AnyDesk, TeamViewer or QuickSupport, or share your screen.",
            "They watch your OTPs and banking app and move money while 'helping'.",
        ],
        truth: "Real customer care never needs control of your phone.",
    },
    Family {
        id: "sextortion",
        name: "Video blackmail",
        line: "Claims to have a private video of you and demands money to delete it.",
        play: [
            "Poses as a stranger, then as 'police' or a 'YouTube officer'.",
            "Claims to have a private or edited video of you.",
            "Threatens to send it to your contacts within hours.",
            "Demands money to delete it.",
            "Paying leads to more demands.",
        ],
        truth: "Don't pay. Save the evidence, block them and report on cybercrime.gov.in or call 1930. You are not the one in trouble.",
    },
    Family {
        id: "otp_theft",
        name: "OTP request",
        line: "Asks you to read out or forward an OTP 'sent by mistake' or 'needed to verify'.",
        play: [
            "Poses as a delivery agent, bank staff or a friend.",
            "Says an OTP was sent to you by mistake or is needed to cancel an order.",
            "Keeps you on the line while the OTP is still valid.",
            "Asks you to read out or forward the OTP.",
            "The OTP approves a payment or a login on your account.",
        ],
        truth: "An OTP is like your signature. No bank, company or delivery agent needs you to tell them yours.",
    },
    Family {
        id: "fake_care",
        name: "Fake customer care",
        line: "Gives a 'helpline' that is really a scammer's mobile.",
        play: [
            "Poses as customer care, often as a top search result or in a message.",
            "Promises a refund or quick fix.",
            "Says the refund window closes soon.",
            "Asks for card details, OTP or a screen-share app.",
            "They take money instead of refunding it.",
        ],
        truth: "Take helpline numbers only from the official app or the back of your card, not from messages or search ads.",
    },
];

pub fn get(id: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f.id == id)
}
