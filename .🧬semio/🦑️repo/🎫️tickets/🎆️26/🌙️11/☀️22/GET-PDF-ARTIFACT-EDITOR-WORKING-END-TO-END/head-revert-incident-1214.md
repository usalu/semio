# 🩹️ HEAD Revert Incident (2026-12-14 06:13)

## What happened

At about 06:13 CET a writer outside this session reset about 60 live files to their git `HEAD` blobs (commit `934560b5ec91`, 01:38). Two files went back to an even older copy. The reset wiped out every change this session and its agents had made since 01:38. It touched:

- the typed tempfail and disk-full evidence (`🎟️admission`, `🧩️component-pass`, `🧯️warden-retry`, `💽️recovery`)
- the driver-stages retry ports
- the fleet-fetch fallback and the setup classifier
- the offload 401 mapping
- the products reservation debit
- the `view_cache` retirement on close
- `TreeNestedProvider`
- the TextEditor fixes
- the table kit `presentation`
- the broker line measure
- and others

The symptom: the playground's tempfail retry ran an old, message-text-based classifier, and the temporary trace never fired.

## Recovery

- Each run-source capture leaves a full tree snapshot under `~/.lv/o/3f08/c/<digest>/`. The snapshot `5aa365295685` was taken at 06:12, one minute before the reset.
- `restore-from-snapshot.py` copies a snapshot file back only when all of these hold:
  - the live file is byte-identical to its HEAD blob
  - the live file changed after the given time
  - the snapshot holds different bytes

  This leaves every later legitimate edit alone. It restored 60 files.
- Two files had been reset to a pre-HEAD copy: the reservation module and `🌳️Tree/📏️row-alignment`. Their only difference from the snapshot was this session's edits, so I copied them back by hand.
- Verified afterwards: reservation tests 3/3, recovery tests 12/12.

## Usage

```
.venv/bin/python -I restore-from-snapshot.py ~/.lv/o/3f08/c/<digest> --since <epoch> [--write]
```
