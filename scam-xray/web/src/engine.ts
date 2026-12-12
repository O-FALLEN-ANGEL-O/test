// Loads the Rust engine (WebAssembly). The message is analysed here, on the device.
import init, { analyze_json, families_json } from './engine/xray_engine.js';

export interface Note { level: 'bad' | 'warn' | 'ok'; text: string }
export type Stage = 'disguise' | 'hook' | 'clock' | 'ask' | 'cashout';
export interface Flag { id: string; stage: Stage; weight: number; title: string; why: string; spans: [number, number][]; quotes: string[] }
export interface Indicator { kind: 'link' | 'phone' | 'upi' | 'email'; value: string; key: string; masked: string; span: [number, number]; notes: Note[] }
export interface Family { id: string; name: string; line: string; play: string[]; truth: string }
export interface PlayStep { stage: Stage; label: string; text: string; evidence: string[]; seen: boolean }
export interface Report {
  score: number;
  verdict: 'clear' | 'suspicious' | 'likely' | 'scam';
  headline: string;
  family: Family | null;
  flags: Flag[];
  indicators: Indicator[];
  play: PlayStep[];
  positives: string[];
  sender: Note[];
}

let ready: Promise<unknown> | null = null;

export function loadEngine(): Promise<unknown> {
  if (!ready) {
    ready = import.meta.env.MODE === 'single'
      ? import('./engine/xray_engine_bg.wasm?url').then((m) => {
          const b64 = (m.default as string).split(',')[1];
          const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
          return init({ module_or_path: bytes });
        })
      : init();
  }
  return ready;
}

export const analyze = (text: string, from: string): Report => JSON.parse(analyze_json(text, from));
export const families = (): Family[] => JSON.parse(families_json());
