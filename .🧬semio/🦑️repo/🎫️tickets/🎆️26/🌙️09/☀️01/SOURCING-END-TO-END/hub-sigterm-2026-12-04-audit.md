# Hub Cargo SIGTERM Audit — 2026-12-04

## Observed outcome

The archived `🗑️generated/presence-live-2026-12-04-1726-cargo-sigterm/` contains supervisor PID 80149 and exit status 1. The incident process observation identified Cargo PID 15077; the archived Hub log reports Cargo terminated by SIGTERM and `Cargo artifact build failed`; the Cargo phase lasted 1,940.906 seconds. The failure occurred around 17:25 CET. The archived supervisor log is empty. The later producer is a separate invocation, not evidence about the sender of this signal.

## Governor evidence

The default macOS machine-wide governor directory, as derived from `hostCapacityDirectoryV1`, is `~/Library/Caches/semio/host-capacity/warden`. Its `alarms.jsonl` was read over 16:50–17:30 CET on 2026-12-04. It records guard suspensions and resumes, but zero cancellation actions in that interval; no entry for PID 15077 appears in the journal. The current `cancelled` directory has no records. Retention and a possible non-default governor directory limit the inference: this is absence of recorded evidence, not proof that no other process sent SIGTERM. Neither `warden.log` nor `warden.log.1` contains PID 15077 or 80149.

The Hub log says the presentation unit waited without holding a compile slot, and that its reservation-growth request was withdrawn. It does not identify a lost slot as terminating Cargo. Those messages alone do not establish the sender or a causal link. There is no identified owner-loss, watchdog, or source-drift notice associated with the terminal SIGTERM in the available log.

## Control-flow boundary

At `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:1355`, the local `cancel` callback first sets `cancelled = true`, then stops the watchers and terminates the owned child tree. Source drift, abort and deadline call that callback. The failure at line 1474 is formatted `cancelled` only when that flag is true. The observed `failed` therefore shows the invocation did not reach that branch with its own cancellation flag set; it does not identify an external signal sender. The Cargo child was spawned detached on non-Windows systems. Matching authenticated warden records would instead return the typed warden cancellation for retry. A bare SIGTERM without such evidence becomes an ordinary terminal failure; indiscriminately retrying it would mask explicit cancellation or unknown process failures.

## Limits and next step

No durable record reviewed attributes the signal. Exact sender, lost-ownership hypothesis, and watchdog hypothesis remain unproved. A reproducible production defect has not been established; do not change retry behavior based on this incident alone. A future low-impact process-lifecycle recorder should capture sender identity only where the OS can authenticate it, plus structured owner/lease/watchdog cancellation reasons and process start identity, without credentials; exercise known owned cancellation, unknown SIGTERM, source drift, and warden-cancellation cases with a language-neutral fixture and an independent process observer. No production code, existing process, or build was changed for this audit.
