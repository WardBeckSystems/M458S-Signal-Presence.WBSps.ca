/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The state of the M458S face: the poll of GET /api/signal-presence and the POSTs of its settings.
 *
 * Why a separate file: the state is one job, apart from the drawing (index.ts). The Ward-Beck Audio Tap runs the
 * eight detectors (this repository's rust/), whether a page looks or not: dead air is an alarm, not a view. The face polls
 * 2 times a second while the rack shows ("lazy off screen").
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

/** The address of the Tap. */
const DAEMON = tapBase();

/** One detector as GET gives it. */
export interface DetectorReply {
  n: number;
  flow: string;
  channel: number | null;
  threshold_db: number;
  hold_s: number;
  return_s: number;
  label: string;
  state: 'off' | 'present' | 'silent' | 'dead-air' | 'no-flow';
  dead_air: boolean;
  level_db: number | null;
  silent_s: number;
  flow_ok: boolean;
  flow_label: string | null;
  channels: number | null;
  dead_channel_on: boolean;
  clip_on: boolean;
  clip_ceiling_decibels: number;
  clip_hold_seconds: number;
  clip_return_seconds: number;
  phase_on: boolean;
  phase_correlation: number;
  phase_hold_seconds: number;
  phase_return_seconds: number;
  short_term_on: boolean;
  short_term_maximum: number;
  integrated_on: boolean;
  integrated_minimum: number;
  integrated_maximum: number;
  loudness_hold_seconds: number;
  loudness_return_seconds: number;
  dead_channel: boolean;
  clip: boolean;
  phase: boolean;
  loudness: boolean;
  dead_channels: number[];
  clip_channels: number[];
  inverted_pairs: [number, number][];
  true_peak_decibels: number | null;
  correlation: number | null;
  short_term_lufs: number | null;
  integrated_lufs: number | null;
}
/** One flow of the Tap, for the SOURCE ring. */
export interface FlowEntry { id: string; label: string; channels: number }
/** GET /api/signal-presence. */
export interface PresenceState { detectors: DetectorReply[]; flows: FlowEntry[] }

/** A detector with no Tap. Why: the face draws its eight modules before the Tap answers. */
const blank = (detectorNumber: number): DetectorReply => ({
  n: detectorNumber, flow: '', channel: null, threshold_db: -50, hold_s: 10, return_s: 2, label: '', state: 'off', dead_air: false,
  level_db: null, silent_s: 0, flow_ok: false, flow_label: null, channels: null,
  dead_channel_on: false, clip_on: true, clip_ceiling_decibels: -1, clip_hold_seconds: 0, clip_return_seconds: 2, phase_on: true, phase_correlation: -0.8, phase_hold_seconds: 2, phase_return_seconds: 2,
  short_term_on: false, short_term_maximum: -18, integrated_on: false, integrated_minimum: -24, integrated_maximum: -22, loudness_hold_seconds: 3, loudness_return_seconds: 3,
  dead_channel: false, clip: false, phase: false, loudness: false, dead_channels: [], clip_channels: [], inverted_pairs: [], true_peak_decibels: null, correlation: null, short_term_lufs: null, integrated_lufs: null,
});
/** The state with no Tap. */
export const fresh = (): PresenceState => ({ detectors: Array.from({ length: 8 }, (_, detectorIndex) => blank(detectorIndex + 1)), flows: [] });

/** The client of /api/signal-presence. Why: one poll serves all eight modules. */
class PresenceClient {
  reply: PresenceState = fresh();
  online = false;
  private listeners = new Set<() => void>();
  private timer = new ShownTimer(500, () => void this.poll());
  private busy = false;

  /** Adds a listener for a new reply. Why: index.ts paints then. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Polls while `element` shows. Why: a hidden rack must not load the Tap. */
  watch(element: Element): void { this.timer.watch(element); }
  private take(reply: PresenceState): void { this.reply = reply; this.online = true; this.listeners.forEach((listener) => listener()); }

  /** Reads GET once; with no reply it shows NO TAP. */
  async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      this.take(await (await fetch(`${DAEMON}/api/signal-presence`, { cache: 'no-store' })).json());
    } catch {
      if (this.online) { this.online = false; this.reply = fresh(); this.listeners.forEach((listener) => listener()); }
    } finally { this.busy = false; }
  }

  /** Sends one setting of detector `detectorNumber`. Why: the keys and screens change one setting at a time; the reply repaints. */
  set(detectorNumber: number, body: Record<string, unknown>): void {
    if (!this.online) return;
    void fetch(`${DAEMON}/api/signal-presence`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ n: detectorNumber, ...body }) })
      .then(async (response) => { if (response.ok) this.take(await response.json()); })
      .catch(() => {});
  }
}

/** The one client of the face. */
export const presence = new PresenceClient();
