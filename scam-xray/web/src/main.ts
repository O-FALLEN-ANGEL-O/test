import './style.css';
import { analyze, families, loadEngine, type Family, type Indicator, type Report } from './engine';
import { EXAMPLES } from './examples';
import { feed, fingerprint, lookup, sendReport, stats, type LookupRow } from './api';

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const esc = (s: string) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);

const msg = $<HTMLTextAreaElement>('msg');
const from = $<HTMLInputElement>('from');
const film = $('film');

let current: { report: Report; text: string; channel: string; example: boolean } | null = null;
let channel = 'sms';
let famIndex = new Map<string, Family>();

// ---------------- film ----------------

function renderFilm(text: string, r: Report, example: boolean) {
  $('film-tag').textContent = example ? 'Example message' : 'Your message';
  const d = new Date();
  $('film-id').textContent = `XR ${d.toLocaleDateString('en-IN', { day: '2-digit', month: 'short', year: 'numeric' })} · ${d.toLocaleTimeString('en-IN', { hour: '2-digit', minute: '2-digit' })}`;

  // Number findings in the order they first appear in the message.
  const withSpans = r.flags.filter((f) => f.spans.length);
  withSpans.sort((a, b) => a.spans[0][0] - b.spans[0][0]);
  const num = new Map(withSpans.map((f, i) => [f.id, i + 1]));
  const owner: (number | 0)[] = new Array(text.length).fill(0);
  // Heavier findings claim overlapping text first.
  [...withSpans].sort((a, b) => b.weight - a.weight).forEach((f) => {
    for (const [s, e] of f.spans) for (let i = s; i < e && i < text.length; i++) if (!owner[i]) owner[i] = num.get(f.id)!;
  });
  const ind: boolean[] = new Array(text.length).fill(false);
  for (const i of r.indicators) for (let k = i.span[0]; k < i.span[1]; k++) ind[k] = true;

  let html = '';
  let i = 0;
  while (i < text.length) {
    const o = owner[i];
    const isInd = !o && ind[i];
    let j = i + 1;
    while (j < text.length && owner[j] === o && (!o ? ind[j] === isInd : true)) j++;
    const chunk = esc(text.slice(i, j));
    if (o) {
      const last = j >= text.length || owner[j] !== o;
      html += `<mark data-n="${o}">${chunk}${last ? `<sup>${o}</sup>` : ''}</mark>`;
    } else if (isInd) html += `<span class="ind">${chunk}</span>`;
    else html += chunk;
    i = j;
  }
  $('film-text').innerHTML = html || '<span class="empty">Nothing pasted yet.</span>';

  const notes = withSpans.map((f) => `<li data-n="${num.get(f.id)}"><b>${num.get(f.id)}</b>${esc(f.title)}</li>`);
  const unspanned = r.flags.filter((f) => !f.spans.length).map((f) => `<li><b>·</b>${esc(f.title)}</li>`);
  $('margin').innerHTML = notes.concat(unspanned).join('') || '<li class="none">No warning signs marked.</li>';

  film.classList.remove('scanning');
  void film.offsetWidth;
  film.classList.add('scanning');
  return num;
}

function hover(e: Event, on: boolean) {
  const n = (e.target as HTMLElement).closest('[data-n]')?.getAttribute('data-n');
  if (!n) return;
  film.querySelectorAll(`[data-n="${n}"]`).forEach((el) => el.classList.toggle('hot', on));
}
film.addEventListener('mouseover', (e) => hover(e, true));
film.addEventListener('mouseout', (e) => hover(e, false));

// ---------------- verdict dial ----------------

function renderDial(score: number) {
  const cx = 60, cy = 62, r = 48;
  const pt = (v: number, rr = r) => {
    const a = Math.PI * (1 - v / 100);
    return [cx + rr * Math.cos(a), cy - rr * Math.sin(a)];
  };
  const arc = (a: number, b: number, color: string, w: number) => {
    const [x1, y1] = pt(a), [x2, y2] = pt(b);
    return `<path d="M${x1.toFixed(1)} ${y1.toFixed(1)} A${r} ${r} 0 0 1 ${x2.toFixed(1)} ${y2.toFixed(1)}" fill="none" stroke="${color}" stroke-width="${w}"/>`;
  };
  const [nx, ny] = pt(score, r - 6);
  $('dial').innerHTML =
    arc(0, 19.5, '#3c9a6a', 9) + arc(20.5, 44.5, '#d9a23a', 9) + arc(45.5, 69.5, '#e2683f', 9) + arc(70.5, 100, '#c62a17', 9) +
    `<line x1="${cx}" y1="${cy}" x2="${nx.toFixed(1)}" y2="${ny.toFixed(1)}" stroke="#111" stroke-width="3" stroke-linecap="round"/>` +
    `<circle cx="${cx}" cy="${cy}" r="5" fill="#111"/>` +
    `<text x="${cx}" y="${cy - 16}" text-anchor="middle" font-size="17" font-weight="800" fill="#111" font-family="Schibsted Grotesk, sans-serif">${score}</text>`;
}

const VERDICT_LABEL = { clear: 'No match', suspicious: 'Suspicious', likely: 'Likely scam', scam: 'Scam' } as const;

function renderVerdict(r: Report) {
  renderDial(r.score);
  const v = $('verdict');
  v.dataset.v = r.verdict;
  $('v-label').textContent = `Score ${r.score} of 100 · ${VERDICT_LABEL[r.verdict]}`;
  $('v-head').textContent = r.headline + '.';
  $('v-line').textContent = r.family
    ? r.family.line
    : r.verdict === 'clear'
      ? "Nothing matched the tricks we know. That doesn't prove it's safe: if it asks for money, an OTP, a PIN or an app install, stop."
      : 'It shows parts of a scam, but not one we can name for sure.';
}

// ---------------- play ----------------

function renderPlay(r: Report) {
  const f = r.family;
  $('play-h').textContent = r.verdict === 'clear' ? 'The five moves of a scam' : 'How this scam plays out';
  $('play-sub').textContent = r.verdict === 'clear' ? 'For comparison: this message makes none of the dangerous moves (hook, hurry or ask).' : f
    ? `Every “${f.name}” scam follows these five moves. Red quotes come from the message.`
    : 'Every scam has the same five moves. Red quotes come from the message.';
  $('play').innerHTML = r.play
    .map((s, i) => {
      const ev = s.evidence.length ? `<ul class="ev">${s.evidence.map((q) => `<li>${esc(q)}</li>`).join('')}</ul>` : '';
      const later = !s.seen && f && s.stage !== 'cashout' ? '<span class="later">Not in this message. Often comes next.</span>' : '';
      return `<li class="${s.seen ? 'seen' : ''}"><span class="st"><b>${i + 1}</b> / 5</span><h3>${esc(s.label)}</h3><p>${esc(s.text)}</p>${ev}${later}</li>`;
    })
    .join('');
  const t = $('truth');
  t.innerHTML = f ? `<b>The truth:</b> ${esc(f.truth)}` : '<b>The rule that beats almost every scam:</b> no real bank, office or company ever needs your OTP, your UPI PIN, a payment to a personal UPI ID, or an app installed from a link.';
}

// ---------------- report ----------------

const KIND = { link: 'Link', phone: 'Number', upi: 'UPI ID', email: 'Email' } as const;

function reportable(i: Indicator) {
  return !(i.notes.length && i.notes.every((n) => n.level === 'ok'));
}

function renderReport(r: Report, num: Map<string, number>, text: string) {
  const when = new Date().toLocaleString('en-IN', { dateStyle: 'medium', timeStyle: 'short' });
  const rows: [string, string][] = [
    ['Verdict', `${VERDICT_LABEL[r.verdict]} (${r.score}/100)`],
    ['Pattern', r.family ? r.family.name : 'None named'],
    ['Length', `${text.length} characters`],
    ['Checked', `${when}, on this device`],
  ];
  for (const s of r.sender) rows.push(['Sender', s.text]);
  $('rep-meta').innerHTML = rows.map(([k, v]) => `<dt>${k}</dt><dd>${esc(v)}</dd>`).join('');

  const ordered = [...r.flags].sort((a, b) => (num.get(a.id) ?? 99) - (num.get(b.id) ?? 99));
  $('findings').innerHTML = ordered.length
    ? ordered
        .map((f) => {
          const n = num.get(f.id);
          const q = f.quotes.slice(0, 3).map((x) => `“${esc(x)}”`).join('  ');
          return `<li><span class="n">${n ?? '·'}</span><span class="t">${esc(f.title)}</span><span class="w">+${f.weight}</span><p class="why">${esc(f.why)}</p>${q ? `<p class="q">${q}</p>` : ''}</li>`;
        })
        .join('')
    : '<li class="empty-note">No warning signs found.</li>';

  $('inds').innerHTML = r.indicators.length
    ? `<div class="inds">${r.indicators
        .map(
          (i, k) => `<div class="ind-card"><div class="ind-top"><span><span class="ind-kind">${KIND[i.kind]}</span><span class="ind-val">${esc(i.value)}</span></span><span class="crowd-badge" id="cb-${k}">${reportable(i) ? 'Checking wall…' : 'Official'}</span></div>${
            i.notes.length ? `<ul class="notes">${i.notes.map((n) => `<li class="${n.level}">${esc(n.text)}</li>`).join('')}</ul>` : ''
          }</div>`,
        )
        .join('')}</div>`
    : '<p class="empty-note">No numbers, links or UPI IDs in this message.</p>';

  $('positives').innerHTML = r.positives.length ? `<div class="good">${r.positives.map((p) => `<p>${esc(p)}</p>`).join('')}</div>` : '';
}

function renderSteps(r: Report) {
  const f = r.family?.id;
  const steps: string[] = [];
  if (r.verdict === 'scam' || r.verdict === 'likely') {
    steps.push("Don't tap the link, call back, reply or pay. Nothing bad happens if you ignore it.");
    if (f === 'digital_arrest') steps.push('Hang up the video call. Real police never arrest or question anyone over a call. Tell your family.');
    if (f === 'upi_collect') steps.push('Decline the request in your UPI app. You never enter a PIN to receive money.');
    if (f === 'power_cut') steps.push("Check your bill on the electricity board's own website or app. Don't call the number in the SMS.");
    if (f === 'task_job' || f === 'investment') steps.push("Don't pay any 'task', 'tax' or 'withdrawal' fee. The money shown on their dashboard isn't real.");
    if (f === 'sextortion') steps.push("Don't pay. Save screenshots, then block and report. You are not the one in trouble.");
    steps.push(current?.channel === 'whatsapp' ? 'Block and report the number inside WhatsApp.' : 'Block the sender.');
    steps.push('If you already shared an OTP, PIN or card number, call your bank on the number printed on your card and block the card and UPI now.');
    steps.push('Report the number or SMS on Chakshu (sancharsaathi.gov.in) so it can be cut off.');
  } else if (r.verdict === 'suspicious') {
    steps.push("Don't act from the message itself. Open the official app, or call the number printed on your card, and check there.");
    steps.push('Never share an OTP or UPI PIN, and never install an app from a link.');
    steps.push('Ask someone you trust before you pay anything.');
  } else {
    steps.push('Nothing matched known tricks. If the message asks for money, an OTP, a PIN or an app install, stop and check anyway.');
    steps.push('Check links by typing the official address yourself instead of tapping.');
  }
  $('steps').innerHTML = steps.map((s) => `<li>${esc(s)}</li>`).join('');
}

// ---------------- crowd list ----------------

let crowdItems: { kind: string; h: string; masked: string }[] = [];

async function checkCrowd(r: Report, keepStatus = false) {
  crowdItems = [];
  const list = r.indicators.map((i, k) => ({ i, k })).filter(({ i }) => reportable(i));
  const hashes = await Promise.all(list.map(({ i }) => fingerprint(i)));
  list.forEach(({ i }, n) => crowdItems.push({ kind: i.kind, h: hashes[n], masked: i.masked }));
  if (!keepStatus) renderCrowdBox(r);
  if (!hashes.length) return;
  let rows: LookupRow[] = [];
  try {
    rows = await lookup(hashes);
  } catch {
    list.forEach(({ k }) => setBadge(k, 'Wall offline', false));
    return;
  }
  list.forEach(({ k }, n) => {
    const row = rows.find((x) => x.h === hashes[n]);
    if (row && row.reports > 0) {
      const fam = row.family ? famIndex.get(row.family)?.name : null;
      setBadge(k, `Reported by ${row.reports} ${row.reports === 1 ? 'person' : 'people'}${fam ? ` · ${fam}` : ''}`, true);
    } else setBadge(k, 'Not reported yet', false);
  });
}

function setBadge(k: number, text: string, hit: boolean) {
  const b = document.getElementById(`cb-${k}`);
  if (!b) return;
  b.textContent = text;
  b.classList.toggle('hit', hit);
}

function renderCrowdBox(r: Report) {
  const btn = $<HTMLButtonElement>('report-btn');
  $('crowd-status').textContent = '';
  const box = $('crowd');
  box.querySelector('.confirm')?.remove();
  if (!crowdItems.length) {
    btn.disabled = true;
    $('crowd-text').textContent = 'Nothing to add: this message has no number, link or UPI ID to warn others about.';
    return;
  }
  btn.disabled = r.verdict === 'clear';
  $('crowd-text').textContent =
    r.verdict === 'clear'
      ? 'This message looks fine, so there is nothing to report.'
      : `Add ${crowdItems.map((c) => c.masked).join(', ')} to the public report wall so others get warned.`;
}

$('report-btn').addEventListener('click', () => {
  if (!current || !crowdItems.length) return;
  const box = $('crowd');
  if (box.querySelector('.confirm')) return;
  const div = document.createElement('div');
  div.className = 'confirm';
  div.innerHTML = `<p class="fine">This sends ${crowdItems.length === 1 ? 'one fingerprint' : `${crowdItems.length} fingerprints`} and the masked label${crowdItems.length === 1 ? '' : 's'} shown above. The message text stays on your device.</p>
    <div class="crowd-actions"><button class="primary" id="send-yes">Send report</button><button class="ghost" id="send-no">Cancel</button></div>`;
  box.appendChild(div);
  $('send-no').addEventListener('click', () => div.remove());
  $('send-yes').addEventListener('click', async () => {
    const yes = $<HTMLButtonElement>('send-yes');
    yes.disabled = true;
    yes.textContent = 'Sending…';
    try {
      const res = await sendReport(crowdItems, current!.report.family?.id ?? null, current!.channel);
      div.remove();
      $('crowd-status').textContent = `Thank you. ${res.saved} item${res.saved === 1 ? '' : 's'} added to the wall.`;
      $<HTMLButtonElement>('report-btn').disabled = true;
      loadWall();
      checkCrowd(current!.report, true);
    } catch (err) {
      yes.disabled = false;
      yes.textContent = 'Send report';
      const m = (err as Error).message;
      $('crowd-status').textContent = m === 'offline' || m.includes('abort') ? "Couldn't reach the report wall. Check your connection and try again." : m;
    }
  });
});

// ---------------- wall ----------------

function ago(ms: number) {
  const s = Math.max(0, (Date.now() - ms) / 1000);
  if (s < 90) return 'just now';
  if (s < 3600) return `${Math.round(s / 60)} min ago`;
  if (s < 86400) return `${Math.round(s / 3600)} h ago`;
  return `${Math.round(s / 86400)} d ago`;
}

async function loadWall() {
  const st = $('stats');
  const fd = $('feed');
  try {
    const [s, items] = await Promise.all([stats(), feed()]);
    const rows = s.families.filter((f) => f.n > 0);
    const max = Math.max(1, ...rows.map((r) => r.n));
    st.innerHTML = rows.length
      ? `<div class="bars">${rows
          .map((r) => `<div class="bar"><span>${esc(r.family ? famIndex.get(r.family)?.name ?? r.family : 'Unnamed pattern')}</span><span class="track"><span class="fill" style="width:${((r.n / max) * 100).toFixed(1)}%"></span></span><span class="num">${r.n}</span></div>`)
          .join('')}</div><p class="fine">${s.total} report${s.total === 1 ? '' : 's'} in total.</p>`
      : '<div class="wall-empty"><strong>No reports in the last 30 days.</strong>When someone reports a scam, its type shows up here.</div>';
    fd.innerHTML = items.length
      ? items
          .slice(0, 24)
          .map((r) => `<li><span class="m">${esc(r.masked)}</span><span class="when">${ago(r.at)}</span><span class="f">${esc(KIND[r.kind as keyof typeof KIND] ?? r.kind)} · ${esc(r.family ? famIndex.get(r.family)?.name ?? r.family : 'Unnamed')} · via ${esc(r.channel)}</span></li>`)
          .join('')
      : '<li class="wall-empty"><strong>The wall is empty.</strong>X-ray a scam message above and press "Report to the wall" to be the first.</li>';
  } catch {
    const off = "<div class=\"wall-empty\"><strong>The report wall isn't reachable right now.</strong>Checks still work: they run on your device.</div>";
    st.innerHTML = off;
    fd.innerHTML = '';
  }
}

// ---------------- tricks ----------------

function renderTricks(list: Family[]) {
  $('trick-list').innerHTML = list
    .map((f) => `<article class="trick"><h3>${esc(f.name)}</h3><p>${esc(f.line)}</p><p class="tr">${esc(f.truth)}</p></article>`)
    .join('');
}

// ---------------- run ----------------

function run(text: string, sender: string, example = false) {
  const report = analyze(text, sender);
  current = { report, text, channel, example };
  const num = renderFilm(text, report, example);
  renderVerdict(report);
  renderPlay(report);
  renderReport(report, num, text);
  renderSteps(report);
  checkCrowd(report);
}

function setChannel(v: string) {
  channel = v;
  document.querySelectorAll<HTMLButtonElement>('#channel button').forEach((b) => b.setAttribute('aria-checked', String(b.dataset.v === v)));
}

function loadExample(id: string, scroll = false) {
  const ex = EXAMPLES.find((e) => e.id === id)!;
  msg.value = ex.text;
  from.value = ex.from;
  setChannel(ex.channel);
  document.querySelectorAll<HTMLButtonElement>('#examples button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.id === id)));
  run(ex.text, ex.from, true);
  if (scroll && window.matchMedia('(max-width: 900px)').matches) document.querySelector('.lightbox')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
}

function wire() {
  $('examples').innerHTML = EXAMPLES.map((e) => `<button type="button" data-id="${e.id}" aria-pressed="false">${e.safe ? '<span class="ok-dot"></span>' : ''}${esc(e.label)}</button>`).join('');
  $('examples').addEventListener('click', (e) => {
    const id = (e.target as HTMLElement).closest('button')?.dataset.id;
    if (id) loadExample(id, true);
  });
  $('channel').addEventListener('click', (e) => {
    const v = (e.target as HTMLElement).closest('button')?.dataset.v;
    if (v) setChannel(v);
  });
  $('form').addEventListener('submit', (e) => {
    e.preventDefault();
    const text = msg.value.trim();
    if (!text) {
      msg.focus();
      return;
    }
    document.querySelectorAll('#examples button').forEach((b) => b.setAttribute('aria-pressed', 'false'));
    run(text, from.value, false);
    if (window.matchMedia('(max-width: 900px)').matches) document.querySelector('.lightbox')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  });
  $('clear').addEventListener('click', () => {
    msg.value = '';
    from.value = '';
    msg.focus();
  });
  $('paste').addEventListener('click', async () => {
    try {
      const t = await navigator.clipboard.readText();
      if (t) msg.value = t.slice(0, 4000);
    } catch {
      msg.focus();
      msg.placeholder = 'Long-press here and choose Paste';
    }
  });

  let deferred: (Event & { prompt?: () => Promise<void> }) | null = null;
  window.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    deferred = e;
    $('install').hidden = false;
  });
  $('install').addEventListener('click', async () => {
    if (!deferred?.prompt) return;
    await deferred.prompt();
    deferred = null;
    $('install').hidden = true;
  });
}

async function start() {
  wire();
  await loadEngine();
  const fams = families();
  famIndex = new Map(fams.map((f) => [f.id, f]));
  renderTricks(fams);

  // Text shared into the installed app (Android share sheet) arrives as URL params.
  const p = new URLSearchParams(location.search);
  const shared = [p.get('text'), p.get('title'), p.get('url')].filter(Boolean).join('\n').trim();
  if (shared) {
    history.replaceState(null, '', location.pathname + location.hash);
    msg.value = shared.slice(0, 4000);
    run(msg.value, '', false);
  } else {
    loadExample('power');
  }
  loadWall();

  if ('serviceWorker' in navigator && import.meta.env.PROD && import.meta.env.MODE !== 'single') {
    navigator.serviceWorker.register('/sw.js').catch(() => {});
  }
}

start().catch((err) => {
  console.error(err);
  $('film-text').textContent = "The checker couldn't start in this browser. Try updating it.";
});
