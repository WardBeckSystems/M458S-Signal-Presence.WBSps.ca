# MIDI 2.0 profile: Signal-Presence.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## signal-presence (bucket ANALYZERS, 21)

Profile `7D 00 00 15 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `signal-presence/N/clip` | bool |
| `signal-presence/N/clip_ceiling` | number |
| `signal-presence/N/clip_hold` | number |
| `signal-presence/N/clip_on` | bool |
| `signal-presence/N/clip_return` | number |
| `signal-presence/N/clip_samples` | number |
| `signal-presence/N/dead_air` | bool |
| `signal-presence/N/dead_channel` | bool |
| `signal-presence/N/dead_channel_on` | bool |
| `signal-presence/N/hold` | number |
| `signal-presence/N/integrated_maximum` | number |
| `signal-presence/N/integrated_minimum` | number |
| `signal-presence/N/integrated_on` | bool |
| `signal-presence/N/loudness` | bool |
| `signal-presence/N/loudness_hold` | number |
| `signal-presence/N/loudness_return` | number |
| `signal-presence/N/phase` | bool |
| `signal-presence/N/phase_correlation` | number |
| `signal-presence/N/phase_hold` | number |
| `signal-presence/N/phase_on` | bool |
| `signal-presence/N/phase_return` | number |
| `signal-presence/N/return` | number |
| `signal-presence/N/short_term_maximum` | number |
| `signal-presence/N/short_term_minimum` | number |
| `signal-presence/N/short_term_on` | bool |
| `signal-presence/N/threshold` | number |
