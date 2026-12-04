# Deployed Scheduler Pause Probe

Verified 2026-12-04 01:10 CET using the normal `repo scheduler prioritize` and `repo scheduler status` entry points. The probe creates private capacity and scheduler directories and owns its process subject. Its only signals were sent to that private child.

| Receipt | Scheduler result |
| --- | --- |
| Absent | The 120-second-old ticket expired and the event recorded `pauseEvidence: unreadable`. |
| Authenticated open interval | The same-aged ticket survived and admitted. The process table confirmed the subject was stopped. |
| Authenticated completed interval | The same-aged ticket survived and admitted after the child resumed. |

The open and completed cases kept the unpaused time below the 90-second heartbeat timeout. The deployed command in this invocation recorded the TypeScript pause diagnostic. The native Rust entry point was not separately exercised. Its current sources resolve the Warden directory within the capacity directory before reading a receipt.

The old Process3D Draw ticket family exhausted its automatic retries. Its latest two losses were during Warden suspensions, based on the private receipt history and stored terminal timestamps. The live journal had already compacted those loss events when inspected. The terminal rows preserve the exits but omit their original pause inspection result, so the exact reason on those earlier writers remains unverified. The current CLI probe is evidence for the fresh entry point, not evidence about the previous long-lived writers.

Reproducible through `repo tools exec --light python -- probe-deployed-scheduler-pause.py` from a repository checkout with the script's ticket path.

## Durable diagnosis at 01:14 CET

The observed pause outcome now survives in the existing terminal `reason` field, for both a lost runner and a queued job whose final ticket is lost. Rust ticks also emit whether pause proof was accepted or unavailable. The change leaves the proof rules and terminal verdict unchanged. Before the fix the new compaction regression captured the `lost` event but the checkpoint had no reason. The complete TypeScript pause suite passed 26 tests and 70 assertions, and seven focused general scheduler tests passed 126 assertions with Ajv and Python oracles. The live CLI probe exposed `warden-pause:unreadable` in the missing-receipt terminal row and still accepted the open and completed receipts. The focused native Rust test is running through the managed entry point in session 54410. Existing global scheduler events were not rewritten.
