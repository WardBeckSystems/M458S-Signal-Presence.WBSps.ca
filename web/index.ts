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
 *   the label      yellow dot matrix, the user's 8-character name (click: the dot keyboard). A fault: two lines of
 *                  big blinking yellow in its place (the house dot alarm).
 *   four lamps     SILENT, CLIP, PHASE, LOUD (XTM#286): green while the condition is watched and well, red blinking
 *                  in alarm, dark while off or silent under HOLD. Click one: the three lower screens are its settings.
 *   SOURCE         the flow it watches (a red ring, BACK / NEXT, click for the list), green while the flow answers.
 *   CHANNEL        ALL, EACH (also a dead channel alarm) or one channel.
 *   THRESHOLD      silence level, true-peak ceiling, phase correlation or loudness limits; OFF for the last three.
 *   HOLD           the fault lasts this long before the alarm.
 *   RETURN         this long without the fault before the alarm clears.
 *
 * The Tap runs the detectors (this repository's rust/, /api/signal-presence); without it the modules stay drawn, unlit.
 */

import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { setDotName, setDotAlarm, clearDotAlarm } from '../../src/views/xtm/lib/dot-name';
import { stepHtml, paintStep, stepScreenClick, type StepOption } from '../../src/views/xtm/lib/dot-step';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { presence, type DetectorReply } from './presence';
import { CONDITIONS, alarmText, lampOf, ringBody, ringOptions, ringValue, type Condition, type Ring } from './conditions';

/** The rings that follow the picked condition. */
const isRing = (key: string): key is Ring => key === 'threshold' || key === 'hold' || key === 'return';

/** Gives the ring of setting `key` of detector `detector`. Why: paintStep and the list both read it. */
function optionsOf(key: string, detector: DetectorReply, condition: Condition): StepOption[] {
  if (isRing(key)) return ringOptions(condition, key, detector);
  if (key === 'flow') {
    const own = presence.reply.flows.map((flow): StepOption => [flow.id, flow.label || flow.id, flow.id, [(flow.label || flow.id).slice(0, 8), flow.id.replace(/^wbs-/, '').slice(0, 8)]]);
    if (detector.flow && !own.some(([value]) => value === detector.flow)) own.unshift([detector.flow, detector.flow, 'not in the Tap now', [detector.flow.slice(0, 8), 'GONE']]);
    return [['', 'OFF', 'watches nothing', ['OFF', '']], ...own];
  }
  const channelCount = detector.channels ?? 2;
  return [['all', 'ALL channels', 'any channel over the threshold is signal', ['ALL', 'CHANNELS']], ['each', 'EACH channel', 'ALL, and one silent channel among live ones is a dead channel', ['EACH', 'CHANNEL']], ...Array.from({ length: channelCount }, (_, channelIndex): StepOption => [String(channelIndex), `CHANNEL ${channelIndex + 1}`, '', ['CH', String(channelIndex + 1)]])];
}
/** The value of setting `key` of `detector` as its ring holds it. */
const currentValue = (key: string, detector: DetectorReply, condition: Condition): string =>
  isRing(key) ? ringValue(condition, key, detector) : key === 'flow' ? detector.flow : detector.channel != null ? String(detector.channel) : detector.dead_channel_on ? 'each' : 'all';
/** The POST body of value `value` of setting `key`. */
const body = (key: string, value: string, condition: Condition): Record<string, unknown> => {
  if (isRing(key)) return ringBody(condition, key, value);
  if (key === 'flow') return { flow: value };
  return value === 'all' || value === 'each' ? { channel: null, dead_channel_on: value === 'each' } : { channel: +value };
};

/** The settings, in the order of the panel: [key, title]. */
const SETTINGS: [string, string][] = [['flow', 'SOURCE'], ['channel', 'CHANNEL'], ['threshold', 'THRESHOLD'], ['hold', 'HOLD'], ['return', 'RETURN']];

/** Gives the HTML (HyperText Markup Language) of module `moduleNumber`. Why: the rack draws the eight once; `paint` fills them. */
function moduleHtml(moduleNumber: number): string {
  return `<section class="wbs-mod sp-mod" data-sp="${moduleNumber}" aria-label="M458S ${moduleNumber} Signal Presence Indicator">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M458S</span></div>
    <div class="sp-label" data-sp-label role="button" tabindex="0" aria-label="M458S ${moduleNumber}: the label (click to name it)"><span class="dm-name"></span></div>
    <div class="sp-lamps">${CONDITIONS.map(([condition, caption]) => `<button type="button" class="sp-condition" data-sp-condition="${condition}" aria-pressed="false" aria-label="M458S ${moduleNumber} ${caption}: its settings"><i class="sp-lamp" data-sp-lamp="${condition}">${caption}</i></button>`).join('')}</div>
    ${SETTINGS.map(([key, title]) => stepHtml(title, key, `M458S ${moduleNumber} ${title}`)).join('')}
    <div class="wbs-mod-does">SIGNAL PRESENCE</div>
  </section>`;
}

/** The view of the PRESENCE rack. Why: the XTM (src/app.ts) mounts it on ANALYZERS ▸ PRESENCE. */
export class PresenceView {
  /** The condition whose THRESHOLD, HOLD and RETURN each module shows: module number → condition. */
  private picked = new Map<number, Condition>();

  constructor(private element: HTMLElement) {}

  /** The condition picked on module `moduleNumber`. */
  private conditionOf(moduleNumber: number): Condition { return this.picked.get(moduleNumber) ?? 'silence'; }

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
    const lampButton = target.closest<HTMLElement>('[data-sp-condition]');
    if (lampButton) {
      this.picked.set(+lampButton.closest<HTMLElement>('[data-sp]')!.dataset.sp!, lampButton.dataset.spCondition as Condition);
      this.paint();
      return;
    }
    if (labelScreen) {
      const detector = this.detectorOf(labelScreen);
      if (!detector || !presence.online) return;
      openDotKeyboard({ title: `M458S ${detector.n}`, value: detector.label, maximum: 8, done: (name) => presence.set(detector.n, { label: name }) });
      return;
    }
    if (stepScreenClick(clickEvent, (step) => { const detector = this.detectorOf(step); return detector ? optionsOf(step.dataset.step!, detector, this.conditionOf(detector.n)) : undefined; }, (_step, value) => ({ 'sp-v': value }))) return;
    const stepButton = target.closest<HTMLButtonElement>('button[data-step-dir]');
    const step = stepButton?.closest<HTMLElement>('.dm-step');
    const detector = stepButton && this.detectorOf(stepButton);
    if (!stepButton || !step || !detector || stepButton.dataset.spV === undefined) return;
    presence.set(detector.n, body(step.dataset.step!, stepButton.dataset.spV, this.conditionOf(detector.n)));
  }

  /** Paints the eight modules from the last reply. Why: each poll; every part draws again only when it changed. */
  private paint(): void {
    const on = presence.online;
    this.element.querySelectorAll<HTMLElement>('[data-sp]').forEach((moduleElement) => {
      const detector = presence.reply.detectors[+moduleElement.dataset.sp! - 1];
      if (!detector) return;
      moduleElement.classList.toggle('sp-off', !on);
      const condition = this.conditionOf(detector.n);
      moduleElement.querySelectorAll<HTMLButtonElement>('[data-sp-condition]').forEach((button) => {
        const own = button.dataset.spCondition as Condition;
        const [state, title] = on ? lampOf(own, detector) : ['off', 'Start the Ward-Beck Audio Tap: it runs the detectors'];
        button.querySelector<HTMLElement>('[data-sp-lamp]')!.dataset.state = state;
        button.title = `${title} · click: its THRESHOLD, HOLD and RETURN`;
        button.setAttribute('aria-pressed', String(own === condition));
      });
      const labelScreen = moduleElement.querySelector('[data-sp-label] .dm-name');
      const fault = on ? alarmText(detector) : '';
      if (fault) setDotAlarm(labelScreen, fault, 8);
      else { clearDotAlarm(labelScreen); setDotName(labelScreen, detector.label || (on ? `M458S ${detector.n}` : 'NO TAP'), 8, 'yellow'); }
      moduleElement.querySelectorAll<HTMLElement>('.dm-step').forEach((step) => {
        const key = step.dataset.step!;
        paintStep(step, optionsOf(key, detector, condition), currentValue(key, detector, condition), (value) => ({ 'sp-v': value }), key === 'flow' && on && detector.flow_ok);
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
    const condition = this.conditionOf(detector.n);
    const value = key === 'label' ? detector.label : currentValue(key, detector, condition);
    return { module: `M458S ${detector.n} Signal Presence Indicator`, does: 'silence, clipping, phase, loudness → lamps, yellow alarm, IS-07 tallies signal-presence/' + detector.n, control: title, value: value || '-', method: 'POST', path: '/api/signal-presence', body: { n: detector.n, ...(key === 'label' ? { label: value } : body(key, value, condition)) }, read: `/api/signal-presence → .detectors[${detector.n - 1}]` };
  }
}

