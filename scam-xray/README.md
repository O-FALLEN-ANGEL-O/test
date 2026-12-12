# Scam X-ray

Paste a suspicious SMS, WhatsApp message, link or UPI ID. Scam X-ray marks the warning signs on the message like a radiologist marks an X-ray, names the scam, and walks through its five moves: **disguise, hook, clock, ask, cash-out**. Then it tells you what to do and lets you warn others.

The check runs **on your phone**. The scam engine is Rust compiled to WebAssembly, so the message is never uploaded. Only when you choose to report does the app send SHA-256 fingerprints of the numbers, links and UPI IDs, plus a masked label such as `+9198••••••10`.

## What it knows

- **16 scam families** common in India: digital arrest, KYC/account block, electricity disconnection, parcel/customs fee, reward points, fake e-challan, task jobs, stock/crypto tips groups, "pay to receive" UPI requests, "sent by mistake", lottery/KBC, loan apps, screen-share helpdesks, video blackmail, OTP requests and fake customer care.
- **Links:** fake brand domains (`sbi-kyc-update.xyz`), near-miss spellings (`hdfcbanl.com`), punycode, raw IP addresses, shorteners, APK downloads, cheap throw-away endings, WhatsApp/Telegram hand-offs. Official zones that only verified owners can register (`.gov.in`, `.nic.in`, `.bank.in`, `.sbi`) count as safe signals.
- **Numbers:** personal mobiles posing as offices, foreign numbers (with country), toll-free and the 1600 series set aside for banks and financial firms.
- **UPI IDs and emails:** personal UPI handles in payment requests, free mail posing as an office.
- **Sender field:** registered SMS headers (`AX-HDFCBK-T`, with the -P/-S/-T/-G suffix) and plain numbers.
- **Safe signals:** a normal OTP SMS ("do not share") scores as clear rather than as a scam.

Every finding carries a plain reason ("You never enter a UPI PIN to receive money"), and each family ends with the one fact that breaks it.

## Investigate a link

Tap **Investigate link** on any link card and the Worker looks it up for you, so you never open it yourself. Only the link is sent.

- **Where it leads:** follows every redirect (HTTP, meta refresh and simple JavaScript redirects, up to 8 hops) to the final page.
- **Who registered it:** RDAP lookup for each domain on the way: registration date and age, expiry, registrar, owner or "hidden by a privacy service", owner country, registrar abuse email and phone, name servers.
- **Where it's hosted:** IP, network name, address range and the host's abuse contact; flags sites hidden behind Cloudflare.
- **What the page asks for:** page title and the visible form fields (password, OTP, card, PIN, Aadhaar...), and APK downloads. Hidden inputs and script text are ignored.
- **Smarter page checks (no AI, no API keys):** the page's own visible words go through the same scam engine as the message; it flags pages that pull logos straight from the real bank's site, forms that send what you type to another site, `upi://pay` payment links, pushes to WhatsApp or Telegram, and free website builders (blogspot, netlify, firebase...).
- **Known phishing list:** every hop is checked against the free [OpenPhish community feed](https://github.com/openphish/public_feed) (non-commercial use; cached 3 hours).
- **Plain findings:** a days-old domain, a hidden owner on a young domain, a bank name on a site that isn't the bank's, an APK, a password box on a lookalike.
- **Automatic:** risky links are investigated as soon as you X-ray a message. Switch it off with one tick; the choice is remembered on your device.

Private addresses, localhost and odd ports are refused. Results are cached for an hour.

## Report it

- **Short links:** the short-link service's own abuse desk (Bitly, TinyURL, is.gd, Rebrandly, ShortURL.at, T.LY) so it kills the link and the account behind it.
- **Who made it:** the app never tries to unmask anyone. It lists which companies hold the records that identify the person (the short-link account, the domain's real registrant, the hosting customer), and the complaint pack asks the investigating officer to request them. Only the police can make them hand those over.
- **One click:** prefilled emails to the registrar's and host's abuse desks (evidence and dates included), the Cloudflare abuse form when the site hides behind Cloudflare, and Google Safe Browsing so browsers show a red warning.
- **Complaint pack:** everything the government forms ask for (fraud type, medium, date, number, country, links, UPI IDs, why it's fraud, who owns the link, the message text) in one block to copy or save as a file.
- **Government portals:** links to Chakshu (sancharsaathi.gov.in/sfc, when no money was lost) and cybercrime.gov.in (after calling 1930, when money was lost). Both need you to log in with your own mobile number and OTP, so the app can't file for you; you paste the pack and attach a screenshot.

## Layout

```
engine/   Rust rules engine (crate xray-engine). Builds as WASM for the browser and as a library for the Worker.
api/      Rust Cloudflare Worker + D1: the public report wall (lookup, report, feed, stats) and link investigation. Serves web/dist too.
web/      Vite + TypeScript app. Installable (PWA), works offline, accepts text shared from other apps on Android.
```

## Run it

```sh
# 1. engine -> WASM (needs rustup target wasm32-unknown-unknown and wasm-bindgen-cli 0.2.130)
cd web && npm install && npm run engine

# 2. tests
(cd ../engine && cargo test) && (cd ../api && cargo test)

# 3. app only (the report wall shows "offline" without the Worker)
npm run dev

# 4. full stack locally: build the site, then run the Worker with a local D1
npm run build
cd ../api
echo 'IP_SALT="local-dev-only"' > .dev.vars        # gitignored
npx wrangler d1 migrations apply scam-xray --local
npx wrangler dev --local                          # http://127.0.0.1:8787
```

## Deploy (Cloudflare)

```sh
cd api
npx wrangler d1 create scam-xray        # put the printed id into wrangler.toml
npx wrangler d1 migrations apply scam-xray --remote
npx wrangler secret put IP_SALT          # any long random string; never commit it
cd ../web && npm run build && cd ../api && npx wrangler deploy
```

## API

| Method | Path | What it does |
| --- | --- | --- |
| GET | `/api/lookup?h=<hex>,<hex>` | Reports per fingerprint (distinct reporters), last seen, most common family. Max 20. |
| POST | `/api/report` | `{ items: [{kind, h, masked}], family?, channel }`. Validates hashes, masks and family ids; 15 reports per reporter per day; cross-site writes refused. |
| GET | `/api/feed` | Latest reports, masked. |
| GET | `/api/stats` | Reports in the last 30 days by family. |
| GET | `/api/inspect?url=<link>` | Redirect chain, RDAP owner and abuse contacts per domain, hosting, page checks, phishing-list match, findings, report targets and who holds the records. 40 per reporter per day; cached 1 hour. |

No message text is stored. Investigated links are not stored either (only a salted reporter hash and time, for the rate limit). Reporter IPs are kept only as salted hashes for the rate limit.

## Limits

Scam X-ray explains patterns; it can't prove a message is safe. New tricks will slip past rules until they're added. When in doubt, call your bank on the number printed on your card. Lost money: call **1930** or file at cybercrime.gov.in. Report fraud calls and SMS on Chakshu at sancharsaathi.gov.in.

Built by [Prajwal D L](https://praxel.space).
