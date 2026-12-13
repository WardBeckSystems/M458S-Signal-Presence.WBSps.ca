/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the PRESENCE rack (ANALYZERS ▸ PRESENCE): eight M458S Signal Presence Indicators, one unit each.
 *
 * Why: XTM#117 (DSP audit 1.2): dead air on a commentary line, a programme return or a transmitter output lights a
 * lamp, raises the yellow dot alarm and sets an IS-07 tally after the HOLD the operator sets. M458S: the M458 Quad
 * Peak Overload Indicator family, S for signal (user, 2026-12-13: WBS catalogue numbers, each module its own repo).
 *
 * Each module, top to bottom:
 *   the label      yellow dot matrix, the user's 8-character name (click: the dot keyboard). Dead air: two lines of
 *                  big blinking yellow DEAD AIR in its place (the house dot alarm).
 *   the lamp       green while the signal is there (it glows, it goes), dark while silent under HOLD, red blinking
 *                  on dead air.
 *   SOURCE         the flow it watches (a red ring, BACK / NEXT, click for the list), green while the flow answers.
 *   CHANNEL        ALL or one channel.
 *   THRESHOLD      −80 … −20 dBFS: under it is silence.
 *   HOLD           1 … 120 s of silence before DEAD AIR.
 *   RETURN         0 … 60 s of signal before the alarm clears.
 *
 * The Tap runs the detectors (this repo's rust/, /api/signal-presence); without it the modules stay drawn, unlit.
 */

import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { setDotName, setDotAlarm, clearDotAlarm } from '../../src/views/xtm/lib/dot-name';
import { stepHtml, paintStep, stepScreenClick, type StepOpt } from '../../src/views/xtm/lib/dot-step';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { presence, type Det } from './presence';

/** Escapes text for HTML attributes. */
const esc = (v: unknown): string => String(v ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]!));

/** The value lists of the three timing / level rings. Why: a ring of the values an operator uses, not a knob of all. */
const THRESH = [-80, -75, -70, -65, -60, -55, -50, -45, -40, -35, -30, -25, -20];
const HOLD = [1, 2, 3, 5, 8, 10, 15, 20, 30, 45, 60, 90, 120];
const RETURN = [0, 0.5, 1, 2, 3, 5, 10, 20, 30, 60];
/** Seconds as the screen writes them. */
const sec = (s: number) => `${s} S`;

/** Gives the ring of setting `k` of detector `d`. Why: paintStep and the list both read it. */
function optsOf(k: string, d: Det): StepOpt[] {
  if (k === 'flow') {
    const own = presence.s.flows.map((f): StepOpt => [f.id, f.label || f.id, f.id, [(f.label || f.id).slice(0, 8), f.id.replace(/^wbs-/, '').slice(0, 8)]]);
    if (d.flow && !own.some(([v]) => v === d.flow)) own.unshift([d.flow, d.flow, 'not in the Tap now', [d.flow.slice(0, 8), 'GONE']]);
    return [['', 'OFF', 'watches nothing', ['OFF', '']], ...own];
  }
  if (k === 'channel') {
    const n = d.channels ?? 2;
    return [['all', 'ALL channels', 'any channel over the threshold is signal', ['ALL', 'CHANNELS']], ...Array.from({ length: n }, (_, i): StepOpt => [String(i), `CHANNEL ${i + 1}`, '', ['CH', String(i + 1)]])];
  }
  if (k === 'threshold_db') return THRESH.map((v): StepOpt => [String(v), `${v} dBFS`, 'under it is silence', [String(v), 'DBFS']]);
  if (k === 'hold_s') return HOLD.map((v): StepOpt => [String(v), `HOLD ${v} s`, 'silence before DEAD AIR', [sec(v), 'HOLD']]);
  return RETURN.map((v): StepOpt => [String(v), `RETURN ${v} s`, 'signal before the alarm clears', [sec(v), 'RETURN']]);
}
/** The value of setting `k` of `d` as its ring holds it. */
const cur = (k: string, d: Det): string =>
  k === 'flow' ? d.flow : k === 'channel' ? (d.channel == null ? 'all' : String(d.channel)) : String(k === 'threshold_db' ? d.threshold_db : k === 'hold_s' ? d.hold_s : d.return_s);
/** The POST body of value `v` of setting `k`. */
const body = (k: string, v: string): Record<string, unknown> => ({ [k]: k === 'flow' ? v : k === 'channel' ? (v === 'all' ? null : +v) : +v });

/** The settings, in the order of the panel: [key, title]. */
const SETTINGS: [string, string][] = [['flow', 'SOURCE'], ['channel', 'CHANNEL'], ['threshold_db', 'THRESHOLD'], ['hold_s', 'HOLD'], ['return_s', 'RETURN']];

/** Gives the HTML of module `n`. Why: the rack draws the eight once; `paint` fills them. */
function moduleHtml(n: number): string {
  return `<section class="wbs-mod sp-mod" data-sp="${n}" aria-label="M458S ${n} Signal Presence Indicator">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M458S</span></div>
    <div class="sp-label" data-sp-label role="button" tabindex="0" aria-label="M458S ${n}: the label (click to name it)"><span class="dm-name"></span></div>
    <div class="sp-lamp-row"><i class="sp-lamp" data-sp-lamp aria-hidden="true"></i></div>
    ${SETTINGS.map(([k, t]) => stepHtml(t, k, `M458S ${n} ${t}`)).join('')}
    <div class="wbs-mod-does">SIGNAL PRESENCE</div>
  </section>`;
}

/** The view of the PRESENCE rack. Why: the XTM (src/app.ts) mounts it on ANALYZERS ▸ PRESENCE. */
export class PresenceView {
  constructor(private el: HTMLElement) {}

  /** Draws the rack, connects the keys, screens and API hover, and starts the poll. Why: the XTM calls it once. */
  build(): this {
    this.el.innerHTML = `<div class="wbs-bay sp-bay">${[1, 2, 3, 4, 5, 6, 7, 8].map(moduleHtml).join('')}</div>`;
    presence.onChange(() => this.paint());
    presence.watch(this.el);
    this.el.addEventListener('click', (e) => this.click(e));
    registerApiHover((el) => this.apiOf(el));
    this.paint();
    return this;
  }

  /** The detector of the module around `el`. */
  private detOf(el: Element): Det | null {
    const n = +((el.closest<HTMLElement>('[data-sp]')?.dataset.sp) ?? 0);
    return presence.s.detectors[n - 1] ?? null;
  }

  /** Handles a click: a screen opens its list or the keyboard, BACK / NEXT step a setting. */
  private click(e: Event): void {
    const t = e.target as HTMLElement;
    if (!this.el.contains(t)) return;
    const lab = t.closest<HTMLElement>('[data-sp-label]');
    if (lab) {
      const d = this.detOf(lab);
      if (!d || !presence.online) return;
      openDotKeyboard({ title: `M458S ${d.n}`, value: d.label, max: 8, done: (name) => presence.set(d.n, { label: name }) });
      return;
    }
    if (stepScreenClick(e, (g) => { const d = this.detOf(g); return d ? optsOf(g.dataset.step!, d) : undefined; }, (_g, v) => ({ 'sp-v': v }))) return;
    const k = t.closest<HTMLButtonElement>('button[data-step-dir]');
    const g = k?.closest<HTMLElement>('.dm-step');
    const d = k && this.detOf(k);
    if (!k || !g || !d || k.dataset.spV === undefined) return;
    presence.set(d.n, body(g.dataset.step!, k.dataset.spV));
  }

  /** Paints the eight modules from the last reply. Why: each poll; every part draws again only when it changed. */
  private paint(): void {
    const on = presence.online;
    this.el.querySelectorAll<HTMLElement>('[data-sp]').forEach((m) => {
      const d = presence.s.detectors[+m.dataset.sp! - 1];
      if (!d) return;
      m.classList.toggle('sp-off', !on);
      const lamp = m.querySelector<HTMLElement>('[data-sp-lamp]')!;
      lamp.dataset.state = on ? d.state : 'off';
      lamp.title = !on ? 'Start the Ward-Beck Audio Tap: it runs the detectors' : d.state === 'dead-air' ? `DEAD AIR: silent ${d.silent_s} s` : d.state === 'present' ? `signal ${d.level_db ?? '-'} dBFS` : d.state === 'silent' ? `silent ${d.silent_s} s of ${d.hold_s} s` : d.state === 'no-flow' ? 'the flow does not answer' : 'off';
      const scr = m.querySelector('[data-sp-label] .dm-name');
      if (on && d.dead_air) setDotAlarm(scr, `DEAD AIR: ${d.label || d.flow_label || d.flow} silent ${d.silent_s} s`, 8);
      else { clearDotAlarm(scr); setDotName(scr, d.label || (on ? `M458S ${d.n}` : 'NO TAP'), 8, 'yellow'); }
      m.querySelectorAll<HTMLElement>('.dm-step').forEach((g) => {
        const k = g.dataset.step!;
        paintStep(g, optsOf(k, d), cur(k, d), (v) => ({ 'sp-v': v }), k === 'flow' && on && d.flow_ok);
        g.querySelectorAll<HTMLButtonElement>('button').forEach((b) => { b.disabled = !on; });
      });
    });
  }

  /** The API of the control under the pointer. Why: the API hover shows the POST of each setting. */
  private apiOf(el: Element): ApiTarget | null {
    if (!this.el.contains(el)) return null;
    const d = this.detOf(el);
    if (!d) return null;
    const g = (el as HTMLElement).closest<HTMLElement>('.dm-step');
    const k = g?.dataset.step ?? 'label';
    const t = SETTINGS.find(([x]) => x === k)?.[1] ?? 'LABEL';
    const v = k === 'label' ? d.label : cur(k, d);
    return { module: `M458S ${d.n} Signal Presence Indicator`, does: 'dead air → lamp, yellow alarm, IS-07 tally signal-presence/' + d.n, control: t, value: v || '-', method: 'POST', path: '/api/signal-presence', body: { n: d.n, ...(k === 'label' ? { label: v } : body(k, v)) }, read: `/api/signal-presence → .detectors[${d.n - 1}]` };
  }
}

