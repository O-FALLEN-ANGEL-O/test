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

## Layout

```
engine/   Rust rules engine (crate xray-engine). Builds as WASM for the browser and as a library for the Worker.
api/      Rust Cloudflare Worker + D1: the public report wall (lookup, report, feed, stats). Serves web/dist too.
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

No message text is stored. Reporter IPs are kept only as salted hashes for the rate limit.

## Limits

Scam X-ray explains patterns; it can't prove a message is safe. New tricks will slip past rules until they're added. When in doubt, call your bank on the number printed on your card. Lost money: call **1930** or file at cybercrime.gov.in. Report fraud calls and SMS on Chakshu at sancharsaathi.gov.in.

Built by [Prajwal D L](https://praxel.space).
