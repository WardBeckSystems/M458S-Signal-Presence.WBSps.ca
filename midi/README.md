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

Profile `7D 00 00 15 01`. Resources: ResourceList, DeviceInfo, State.

| Parameter | Kind |
|---|---|
| `signal-presence/N/dead_air` | bool |
| `signal-presence/N/hold` | number |
| `signal-presence/N/return` | number |
| `signal-presence/N/threshold` | number |
