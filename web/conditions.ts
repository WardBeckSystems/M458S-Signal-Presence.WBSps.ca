/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The four conditions of an M458S module (XTM (Ward-Beck XTM console) issue XTM#286): what each lamp shows, and the
 * rings that the THRESHOLD, HOLD and RETURN screens hold for the condition that is picked.
 *
 * Why a separate file: the values and their POST (the HTTP (HyperText Transfer Protocol) method) bodies are data,
 * apart from the drawing (index.ts).
 */

import type { StepOption } from '../../src/views/xtm/lib/dot-step';
import type { DetectorReply } from './presence';

export type Condition = 'silence' | 'clip' | 'phase' | 'loudness';
export const CONDITIONS: [Condition, string][] = [['silence', 'SILENT'], ['clip', 'CLIP'], ['phase', 'PHASE'], ['loudness', 'LOUD']];
/** The three rings that follow the picked condition. */
export type Ring = 'threshold' | 'hold' | 'return';

/** The loudness limits to pick from: EBU (European Broadcasting Union) R 128, ATSC (Advanced Television Systems Committee) A/85, short-term alone. */
const LOUDNESS: [value: string, label: string, screen: [string, string], settings: Record<string, unknown>][] = [
  ['off', 'OFF', ['OFF', ''], { short_term_on: false, integrated_on: false }],
  ['r128', 'R 128: integrated −23 ±1 LUFS', ['I -23', 'R128'], { short_term_on: false, integrated_on: true, integrated_minimum: -24, integrated_maximum: -22 }],
  ['a85', 'A/85: integrated −24 ±2 LUFS', ['I -24', 'A85'], { short_term_on: false, integrated_on: true, integrated_minimum: -26, integrated_maximum: -22 }],
  ['s18', 'short-term at most −18 LUFS', ['S -18', 'MAXIMUM'], { short_term_on: true, integrated_on: false, short_term_minimum: -60, short_term_maximum: -18 }],
  ['r128s', 'R 128: integrated −23 ±1 and short-term at most −18 LUFS', ['I -23', 'S -18'], { short_term_on: true, integrated_on: true, integrated_minimum: -24, integrated_maximum: -22, short_term_minimum: -60, short_term_maximum: -18 }],
];
/** The preset that the settings are, or 'custom' (limits set by the API (Application Programming Interface)). */
function loudnessPreset(detector: DetectorReply): string {
  const settings = detector as unknown as Record<string, unknown>;
  return LOUDNESS.find(([, , , wanted]) => Object.entries(wanted).every(([key, value]) => settings[key] === value))?.[0] ?? 'custom';
}

const SILENCE_DECIBELS = [-80, -75, -70, -65, -60, -55, -50, -45, -40, -35, -30, -25, -20];
const CEILING_DECIBELS = [-3, -2, -1, -0.5, -0.1, 0];
const CORRELATION = [-0.95, -0.9, -0.8, -0.5, -0.2];
const HOLD: Record<Condition, number[]> = { silence: [1, 2, 3, 5, 8, 10, 15, 20, 30, 45, 60, 90, 120], clip: [0, 0.5, 1, 2, 5, 10], phase: [0, 1, 2, 3, 5, 10, 30], loudness: [0, 1, 3, 5, 10, 30, 60, 120] };
const RETURN = [0, 0.5, 1, 2, 3, 5, 10, 20, 30, 60];
const HOLD_KEY = { silence: 'hold_s', clip: 'clip_hold_seconds', phase: 'phase_hold_seconds', loudness: 'loudness_hold_seconds' } as const;
const RETURN_KEY = { silence: 'return_s', clip: 'clip_return_seconds', phase: 'phase_return_seconds', loudness: 'loudness_return_seconds' } as const;

/** The value of ring `ring` for `condition` as the ring holds it. */
export function ringValue(condition: Condition, ring: Ring, detector: DetectorReply): string {
  if (ring === 'hold') return String(detector[HOLD_KEY[condition]]);
  if (ring === 'return') return String(detector[RETURN_KEY[condition]]);
  if (condition === 'silence') return String(detector.threshold_db);
  if (condition === 'clip') return detector.clip_on ? String(detector.clip_ceiling_decibels) : 'off';
  if (condition === 'phase') return detector.phase_on ? String(detector.phase_correlation) : 'off';
  return loudnessPreset(detector);
}

/** The states of ring `ring` for `condition`. A value set by the API that is not on the ring is added to it. */
export function ringOptions(condition: Condition, ring: Ring, detector: DetectorReply): StepOption[] {
  const seconds = (title: string, does: string) => (value: number): StepOption => [String(value), `${title} ${value} s`, does, [`${value} S`, title]];
  let options: StepOption[];
  if (ring === 'hold') options = HOLD[condition].map(seconds('HOLD', 'the fault lasts this long before the alarm'));
  else if (ring === 'return') options = RETURN.map(seconds('RETURN', 'this long without the fault before the alarm clears'));
  else if (condition === 'silence') options = SILENCE_DECIBELS.map((level): StepOption => [String(level), `${level} dBFS`, 'under it is silence', [String(level), 'DBFS']]);
  else if (condition === 'clip') options = [['off', 'OFF', 'no clipping alarm', ['OFF', '']], ...CEILING_DECIBELS.map((level): StepOption => [String(level), `${level} dBTP`, 'a true peak over it, or full-scale samples in a row, is clipping', [String(level), 'DBTP']])];
  else if (condition === 'phase') options = [['off', 'OFF', 'no phase alarm', ['OFF', '']], ...CORRELATION.map((level): StepOption => [String(level), `correlation under ${level}`, 'a stereo pair under it is inverted', [String(level), 'PHASE']])];
  else options = LOUDNESS.map(([value, label, screen]): StepOption => [value, label, 'picking it starts a new integrated measurement', screen]);
  const current = ringValue(condition, ring, detector);
  if (!options.some(([value]) => value === current)) options.unshift([current, current, 'set by the API', [current.slice(0, 8), 'API']]);
  return options;
}

/** The POST body of value `value` of ring `ring` for `condition`. */
export function ringBody(condition: Condition, ring: Ring, value: string): Record<string, unknown> {
  if (ring === 'hold') return { [HOLD_KEY[condition]]: +value };
  if (ring === 'return') return { [RETURN_KEY[condition]]: +value };
  if (condition === 'silence') return { threshold_db: +value };
  if (condition === 'clip') return value === 'off' ? { clip_on: false } : { clip_on: true, clip_ceiling_decibels: +value };
  if (condition === 'phase') return value === 'off' ? { phase_on: false } : { phase_on: true, phase_correlation: +value };
  const preset = LOUDNESS.find(([name]) => name === value);
  return preset ? { ...preset[3], reset: true } : {};
}

/** A lamp: its state (off, silent, present, dead-air = red blinking) and its tooltip. */
export function lampOf(condition: Condition, detector: DetectorReply): [state: string, title: string] {
  if (!detector.flow) return ['off', 'no source'];
  if (condition === 'silence') {
    if (detector.state === 'no-flow') return ['no-flow', 'the flow does not answer'];
    if (detector.dead_air) return ['dead-air', `DEAD AIR: silent ${detector.silent_s} s`];
    if (detector.dead_channel) return ['dead-air', `DEAD CHANNEL ${detector.dead_channels.join(', ')}`];
    return detector.state === 'silent' ? ['silent', `silent ${detector.silent_s} s of ${detector.hold_s} s`] : ['present', `signal ${detector.level_db ?? '-'} dBFS`];
  }
  if (condition === 'clip') {
    if (!detector.clip_on) return ['off', 'clipping: off'];
    return detector.clip ? ['dead-air', `CLIPPING: channel ${detector.clip_channels.join(', ')}`] : ['present', `true peak ${detector.true_peak_decibels ?? '-'} dBTP`];
  }
  if (condition === 'phase') {
    if (!detector.phase_on) return ['off', 'phase: off'];
    return detector.phase ? ['dead-air', `PHASE: inverted ${detector.inverted_pairs.map((pair) => pair.join('-')).join(', ')}`] : ['present', `correlation ${detector.correlation ?? '-'}`];
  }
  if (!detector.short_term_on && !detector.integrated_on) return ['off', 'loudness: off'];
  const reading = `short-term ${detector.short_term_lufs ?? '-'}, integrated ${detector.integrated_lufs ?? '-'} LUFS`;
  return detector.loudness ? ['dead-air', `LOUDNESS: ${reading}`] : ['present', reading];
}

/** The text of the yellow dot alarm: the first fault, its head before ':' on the screen. Empty with no fault. */
export function alarmText(detector: DetectorReply): string {
  const name = detector.label || detector.flow_label || detector.flow;
  if (detector.dead_air) return `DEAD AIR: ${name} silent ${detector.silent_s} s`;
  if (detector.dead_channel) return `DEAD CHANNEL: ${name} channel ${detector.dead_channels.join(', ')}`;
  if (detector.clip) return `CLIPPING: ${name} channel ${detector.clip_channels.join(', ')}`;
  if (detector.phase) return `PHASE INVERTED: ${name} channels ${detector.inverted_pairs.map((pair) => pair.join('-')).join(', ')}`;
  if (detector.loudness) return `LOUDNESS: ${name} outside its limits`;
  return '';
}
