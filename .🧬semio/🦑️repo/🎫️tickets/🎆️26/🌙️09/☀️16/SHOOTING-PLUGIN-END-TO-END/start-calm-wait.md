# The two after-load waits that ran out on every start

Root cause (TypeScript, no Rust): a start asks for calm twice at once for one instance (`calmBeforeCameraV1` and the
document-event load). Each wait polled for itself, and each found the program held by the other's poll, which reset its
count of calm polls in a row. The program answered every drain with `idle`. A refused poll also retried on every
macrotask (about 25,000 a second). Fix: `createCalmAfterLoadV1` shares each poll among the waits of an instance and asks
a held program again only when its holder lets go.

Evidence: `calm-probe.mjs` (splices logging into the published bundle; its patterns follow the minified output).

| hardware GPU (`SEMIO_PROBE_GPU=1`) | ready | drawing | load.not-calm | palette open |
| --- | --- | --- | --- | --- |
| before | 1.5 s | 4.6 s | 7.0 s, 7.1 s | 7.7 s |
| after, two runs | 1.0 s, 1.1 s | 2.5 s, 2.6 s | none | 2.5 s, 3.7 s |

Still open under the harness default (SwiftShader, `start-trace.mjs` and `start-trace.py`): software WebGL blocks the main
thread for 1 to 5 s at a time (context creation, shader link status, layout waiting on the GPU). Timers fire late and a
refresh holds the command lane meanwhile, so a wait can still run out there. Drawing 12.5 s before, 9 to 14 s after, on a
machine with load 10 to 17.
