# Test: M458S Signal Presence Indicator

## Automated test

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Signal-Presence.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | The links in the documents |
| `cargo test -p wbs-signal-presence` | The golden test: the Generators' tone 5 s, silence 15 s, tone 5 s with HOLD 10 s and RETURN 2 s sets DEAD AIR at 15 s and clears it at 22 s, each within 100 ms. A tone under THRESHOLD is silence. Speech gaps under HOLD and one word under RETURN change nothing. One channel picked ignores the others. The settings are kept in range. Eight devices; every parameter reads a value. |
| The XTM, headless, on ANALYZERS ▸ PRESENCE | 8 M458S modules, their lamps and their 40 setting rings |
| `GET /api/signal-presence` (only when the Tap answers) | The keys `detectors`, `flows` |

## Test by hand

1. Open TONES ▸ REF TONES and start a POD-33 REF tone. Open ANALYZERS ▸ PRESENCE. On M458S 1 pick that flow as SOURCE
   and set HOLD to 5 S. Make sure that the lamp is green and the SOURCE screen is green.
2. Stop the tone. Make sure that the lamp goes dark, then after 5 s blinks red, and the label screen shows two lines
   of big blinking yellow DEAD AIR.
3. Open DISCOVERY ▸ NMOS IS-07. Make sure that the tally `M458S 1 · DEAD AIR` is true. Open LOGIC: make sure that
   `signal-presence/1/dead_air` is true.
4. Start the tone again. Make sure that after RETURN (2 s) the lamp is green, the label is back and the tally is false.
5. Click the label screen, type a name (8 characters) and press ENTER. Make sure that it shows in yellow and that the
   tally's label has it.

Last test by hand: not recorded.
