/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the PRESENCE rack (ANALYZERS ▸ PRESENCE): eight M458S Signal Presence Indicators, one unit each.
 *
 * Why: issue XTM#117 of the XTM (Ward-Beck XTM console), DSP (Digital Signal Processing) audit 1.2: dead air on a
 * commentary line, a programme return or a transmitter output lights a lamp, raises the yellow dot alarm and sets an
 * IS-07 tally after the HOLD the operator sets. M458S: the M458 Quad Peak Overload Indicator family, S for signal
 * (user, 2026-12-13: WBS (Ward-Beck Systems) catalogue numbers, each module its own repository).
 *
 * Each module, top to bottom:
 *   the label      yellow dot matrix, the user's 8-character name (click: the dot keyboard). Dead air: two lines of
 *                  big blinking yellow DEAD AIR in its place (the house dot alarm).
 *   the lamp       green while the signal is there (it glows, it goes), dark while silent under HOLD, red blinking
 *                  on dead air.
 *   SOURCE         the flow it watches (a red ring, BACK / NEXT, click for the list), green while the flow answers.
 *   CHANNEL        ALL or one channel.
 *   THRESHOLD      −80 … −20 dBFS: under it is silence.
 *   HOLD           1 … 120 seconds of silence before DEAD AIR.
 *   RETURN         0 … 60 seconds of signal before the alarm clears.
 *
 * The Tap runs the detectors (this repository's rust/, /api/signal-presence); without it the modules stay drawn, unlit.
 */

import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { setDotName, setDotAlarm, clearDotAlarm } from '../../src/views/xtm/lib/dot-name';
import { stepHtml, paintStep, stepScreenClick, type StepOpt } from '../../src/views/xtm/lib/dot-step';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { presence, type DetectorReply } from './presence';

/** The value lists of the three timing / level rings. Why: a ring of the values an operator uses, not a knob of all. */
const THRESHOLD_DECIBELS = [-80, -75, -70, -65, -60, -55, -50, -45, -40, -35, -30, -25, -20];
const HOLD = [1, 2, 3, 5, 8, 10, 15, 20, 30, 45, 60, 90, 120];
const RETURN = [0, 0.5, 1, 2, 3, 5, 10, 20, 30, 60];
/** Seconds as the screen writes them. */
const secondsText = (seconds: number) => `${seconds} S`;

/** Gives the ring of setting `key` of detector `detector`. Why: paintStep and the list both read it. */
function optionsOf(key: string, detector: DetectorReply): StepOpt[] {
  if (key === 'flow') {
    const own = presence.reply.flows.map((flow): StepOpt => [flow.id, flow.label || flow.id, flow.id, [(flow.label || flow.id).slice(0, 8), flow.id.replace(/^wbs-/, '').slice(0, 8)]]);
    if (detector.flow && !own.some(([value]) => value === detector.flow)) own.unshift([detector.flow, detector.flow, 'not in the Tap now', [detector.flow.slice(0, 8), 'GONE']]);
    return [['', 'OFF', 'watches nothing', ['OFF', '']], ...own];
  }
  if (key === 'channel') {
    const channelCount = detector.channels ?? 2;
    return [['all', 'ALL channels', 'any channel over the threshold is signal', ['ALL', 'CHANNELS']], ...Array.from({ length: channelCount }, (_, channelIndex): StepOpt => [String(channelIndex), `CHANNEL ${channelIndex + 1}`, '', ['CH', String(channelIndex + 1)]])];
  }
  if (key === 'threshold_db') return THRESHOLD_DECIBELS.map((level): StepOpt => [String(level), `${level} dBFS`, 'under it is silence', [String(level), 'DBFS']]);
  if (key === 'hold_s') return HOLD.map((seconds): StepOpt => [String(seconds), `HOLD ${seconds} s`, 'silence before DEAD AIR', [secondsText(seconds), 'HOLD']]);
  return RETURN.map((seconds): StepOpt => [String(seconds), `RETURN ${seconds} s`, 'signal before the alarm clears', [secondsText(seconds), 'RETURN']]);
}
/** The value of setting `key` of `detector` as its ring holds it. */
const currentValue = (key: string, detector: DetectorReply): string =>
  key === 'flow' ? detector.flow : key === 'channel' ? (detector.channel == null ? 'all' : String(detector.channel)) : String(key === 'threshold_db' ? detector.threshold_db : key === 'hold_s' ? detector.hold_s : detector.return_s);
/** The POST body of value `value` of setting `key`. */
const body = (key: string, value: string): Record<string, unknown> => ({ [key]: key === 'flow' ? value : key === 'channel' ? (value === 'all' ? null : +value) : +value });

/** The settings, in the order of the panel: [key, title]. */
const SETTINGS: [string, string][] = [['flow', 'SOURCE'], ['channel', 'CHANNEL'], ['threshold_db', 'THRESHOLD'], ['hold_s', 'HOLD'], ['return_s', 'RETURN']];

/** Gives the HTML (HyperText Markup Language) of module `moduleNumber`. Why: the rack draws the eight once; `paint` fills them. */
function moduleHtml(moduleNumber: number): string {
  return `<section class="wbs-mod sp-mod" data-sp="${moduleNumber}" aria-label="M458S ${moduleNumber} Signal Presence Indicator">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M458S</span></div>
    <div class="sp-head"><div class="sp-label" data-sp-label role="button" tabindex="0" aria-label="M458S ${moduleNumber}: the label (click to name it)"><span class="dm-name"></span></div><i class="sp-lamp" data-sp-lamp aria-hidden="true"></i></div>
    ${SETTINGS.map(([key, title]) => stepHtml(title, key, `M458S ${moduleNumber} ${title}`)).join('')}
    <div class="wbs-mod-does">SIGNAL PRESENCE</div>
  </section>`;
}

/** The view of the PRESENCE rack. Why: the XTM (src/app.ts) mounts it on ANALYZERS ▸ PRESENCE. */
export class PresenceView {
  constructor(private element: HTMLElement) {}

  /** Draws the rack, connects the keys, screens and API (Application Programming Interface) hover, and starts the poll. Why: the XTM calls it once. */
  build(): this {
    this.element.innerHTML = `<div class="wbs-bay sp-bay">${[1, 2, 3, 4, 5, 6, 7, 8].map(moduleHtml).join('')}</div>`;
    presence.onChange(() => this.paint());
    presence.watch(this.element);
    this.element.addEventListener('click', (clickEvent) => this.click(clickEvent));
    registerApiHover((element) => this.apiOf(element));
    this.paint();
    return this;
  }

  /** The detector of the module around `element`. */
  private detectorOf(element: Element): DetectorReply | null {
    const moduleNumber = +((element.closest<HTMLElement>('[data-sp]')?.dataset.sp) ?? 0);
    return presence.reply.detectors[moduleNumber - 1] ?? null;
  }

  /** Handles a click: a screen opens its list or the keyboard, BACK / NEXT step a setting. */
  private click(clickEvent: Event): void {
    const target = clickEvent.target as HTMLElement;
    if (!this.element.contains(target)) return;
    const labelScreen = target.closest<HTMLElement>('[data-sp-label]');
    if (labelScreen) {
      const detector = this.detectorOf(labelScreen);
      if (!detector || !presence.online) return;
      openDotKeyboard({ title: `M458S ${detector.n}`, value: detector.label, max: 8, done: (name) => presence.set(detector.n, { label: name }) });
      return;
    }
    if (stepScreenClick(clickEvent, (step) => { const detector = this.detectorOf(step); return detector ? optionsOf(step.dataset.step!, detector) : undefined; }, (_step, value) => ({ 'sp-v': value }))) return;
    const stepButton = target.closest<HTMLButtonElement>('button[data-step-dir]');
    const step = stepButton?.closest<HTMLElement>('.dm-step');
    const detector = stepButton && this.detectorOf(stepButton);
    if (!stepButton || !step || !detector || stepButton.dataset.spV === undefined) return;
    presence.set(detector.n, body(step.dataset.step!, stepButton.dataset.spV));
  }

  /** Paints the eight modules from the last reply. Why: each poll; every part draws again only when it changed. */
  private paint(): void {
    const on = presence.online;
    this.element.querySelectorAll<HTMLElement>('[data-sp]').forEach((moduleElement) => {
      const detector = presence.reply.detectors[+moduleElement.dataset.sp! - 1];
      if (!detector) return;
      moduleElement.classList.toggle('sp-off', !on);
      const lamp = moduleElement.querySelector<HTMLElement>('[data-sp-lamp]')!;
      lamp.dataset.state = on ? detector.state : 'off';
      lamp.title = !on ? 'Start the Ward-Beck Audio Tap: it runs the detectors' : detector.state === 'dead-air' ? `DEAD AIR: silent ${detector.silent_s} s` : detector.state === 'present' ? `signal ${detector.level_db ?? '-'} dBFS` : detector.state === 'silent' ? `silent ${detector.silent_s} s of ${detector.hold_s} s` : detector.state === 'no-flow' ? 'the flow does not answer' : 'off';
      const labelScreen = moduleElement.querySelector('[data-sp-label] .dm-name');
      if (on && detector.dead_air) setDotAlarm(labelScreen, `DEAD AIR: ${detector.label || detector.flow_label || detector.flow} silent ${detector.silent_s} s`, 8);
      else { clearDotAlarm(labelScreen); setDotName(labelScreen, detector.label || (on ? `M458S ${detector.n}` : 'NO TAP'), 8, 'yellow'); }
      moduleElement.querySelectorAll<HTMLElement>('.dm-step').forEach((step) => {
        const key = step.dataset.step!;
        paintStep(step, optionsOf(key, detector), currentValue(key, detector), (value) => ({ 'sp-v': value }), key === 'flow' && on && detector.flow_ok);
        step.querySelectorAll<HTMLButtonElement>('button').forEach((button) => { button.disabled = !on; });
      });
    });
  }

  /** The API of the control under the pointer. Why: the API hover shows the POST of each setting. */
  private apiOf(element: Element): ApiTarget | null {
    if (!this.element.contains(element)) return null;
    const detector = this.detectorOf(element);
    if (!detector) return null;
    const step = (element as HTMLElement).closest<HTMLElement>('.dm-step');
    const key = step?.dataset.step ?? 'label';
    const title = SETTINGS.find(([settingKey]) => settingKey === key)?.[1] ?? 'LABEL';
    const value = key === 'label' ? detector.label : currentValue(key, detector);
    return { module: `M458S ${detector.n} Signal Presence Indicator`, does: 'dead air → lamp, yellow alarm, IS-07 tally signal-presence/' + detector.n, control: title, value: value || '-', method: 'POST', path: '/api/signal-presence', body: { n: detector.n, ...(key === 'label' ? { label: value } : body(key, value)) }, read: `/api/signal-presence → .detectors[${detector.n - 1}]` };
  }
}

