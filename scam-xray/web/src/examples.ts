// Example messages written for this demo, in the shape of real scams reported in India.
// Numbers and web addresses are made up.
export interface Example { id: string; label: string; text: string; from: string; channel: string; safe?: boolean }

export const EXAMPLES: Example[] = [
  {
    id: 'power',
    label: 'Power cut tonight',
    from: '9876543210',
    channel: 'sms',
    text: 'Dear Consumer your electricity power will be disconnected tonight at 9.30 pm because your previous month bill was not update. Please immediately contact our electricity officer 9876543210. Thank you',
  },
  {
    id: 'kyc',
    label: 'KYC block',
    from: '',
    channel: 'sms',
    text: 'Dear SBI user, your YONO account will be blocked today. Please update your PAN card immediately to avoid suspension: https://sbi-kyc-update.xyz/login',
  },
  {
    id: 'arrest',
    label: 'Digital arrest',
    from: '+92 301 2345678',
    channel: 'whatsapp',
    text: 'This is Mumbai Police cyber cell. A FedEx parcel in your name with 5 passports and MDMA drugs was seized at customs. An FIR is registered for money laundering. Join the Skype video call now and do not tell anyone, or you will be arrested today.',
  },
  {
    id: 'task',
    label: 'Part-time job',
    from: '+84 912 345 678',
    channel: 'whatsapp',
    text: 'Hello! We are hiring for part time work from home. Like YouTube videos and earn Rs 3000 per day, daily payout. Contact HR on WhatsApp: wa.me/919812345678',
  },
  {
    id: 'reward',
    label: 'Reward points APK',
    from: '',
    channel: 'sms',
    text: 'Dear Customer, your HDFC credit card reward points worth Rs 7,850 expire today. Redeem now by installing the app: hdfc-rewards.top/Rewards.apk',
  },
  {
    id: 'olx',
    label: 'OLX buyer',
    from: '7012345678',
    channel: 'whatsapp',
    text: 'Sir I am army officer, buying your sofa on OLX for 15000. I have sent a request on PhonePe, please enter your UPI PIN to receive the money. Urgent, I am getting transferred.',
  },
  {
    id: 'post',
    label: 'India Post parcel',
    from: '',
    channel: 'sms',
    text: 'IndiaPost: Your package is held at the warehouse due to an incomplete address. Update within 24 hours or it will be returned: https://indiapost.gov-in.top/track',
  },
  {
    id: 'challan',
    label: 'Red-light challan',
    text: 'Airtel Warning: SPAM | Traffic Notice: your Vehicle KA01MX4417 has been fined INR 2,000 for jumping a red light View: https://t.ly/challan-view8x',
    from: '+91 81239 40562',
    channel: 'sms',
  },
  {
    id: 'otp',
    label: 'Real OTP SMS',
    from: 'AX-HDFCBK-T',
    channel: 'sms',
    safe: true,
    text: '482913 is your OTP for transaction of Rs 1,250.00 at AMAZON on HDFC Bank card ending 1234. Valid for 10 mins. Do not share it with anyone.',
  },
];
