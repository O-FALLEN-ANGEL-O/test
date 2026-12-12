// The public report wall. Only SHA-256 fingerprints and masked labels are sent.
import type { Indicator } from './engine';

export interface LookupRow { h: string; reports: number; last_seen: number; family: string | null }
export interface FeedRow { id: number; at: number; family: string | null; channel: string; kind: string; masked: string }
export interface Stats { total: number; families: { family: string | null; n: number }[] }

export async function fingerprint(i: Pick<Indicator, 'kind' | 'key'>): Promise<string> {
  const data = new TextEncoder().encode(`${i.kind}:${i.key}`);
  const buf = await crypto.subtle.digest('SHA-256', data);
  return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

async function getJson<T>(url: string, init?: RequestInit): Promise<T> {
  const ctl = new AbortController();
  const t = setTimeout(() => ctl.abort(), 8000);
  try {
    const r = await fetch(url, { cache: 'no-cache', ...init, signal: ctl.signal, headers: { 'Content-Type': 'application/json', ...(init?.headers || {}) } });
    const type = r.headers.get('content-type') || '';
    if (!type.includes('application/json')) throw new Error('offline');
    const body = await r.json();
    if (!r.ok) throw new Error(body?.error || `Error ${r.status}`);
    return body as T;
  } finally {
    clearTimeout(t);
  }
}

export const lookup = (hashes: string[]) =>
  getJson<{ results: LookupRow[] }>(`/api/lookup?h=${hashes.join(',')}`).then((r) => r.results);

export const sendReport = (items: { kind: string; h: string; masked: string }[], family: string | null, channel: string) =>
  getJson<{ ok: boolean; saved: number }>('/api/report', { method: 'POST', body: JSON.stringify({ items, family, channel }) });

export const feed = () => getJson<{ items: FeedRow[] }>('/api/feed').then((r) => r.items);
export const stats = () => getJson<Stats>('/api/stats');
