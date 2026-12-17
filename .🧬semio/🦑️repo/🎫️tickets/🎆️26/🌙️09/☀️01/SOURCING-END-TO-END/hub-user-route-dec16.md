# User-Facing Hub Route

`repo dev hub --help` recognizes the user-facing command and its loopback URL and package selection. `DevScript.run` routes `dev hub` through `rootDevHubRequestV1`, `readOwnedBuildInvocationV1`, issuer-controlled providers, cache/runtime leases, and the same `DevLocalHubScript` owner used by the target. `rootDevHubFreshCapabilitiesV1` explicitly creates the original release-mode authority without graph planning when no inherited capability exists; no ticket-generated capability is needed. The owner performs the same font preparation, native host build, selected trusted-catalog publication, readiness and graceful shutdown. This is a source trace and CLI-help confirmation, not a witnessed successful live launch.

The exact intended owner is `repo dev hub http://127.0.0.1:8789 --packages stdio,stdio-text,gis,sourcing,space` with `SEMIO_OFFLOAD=never` supplied through the managed wrapper. For proof, start it once under a fresh ticket-generated log with its actual PID, birth and exit markers, then run `hub-continuation.py --run <fresh-attempt> <owner-log> <pid-marker> <exit-marker> <birth>`. That continuation checks its actual owned listener, readiness, trusted-catalog provenance and package bytes before provisioning users and running the bilingual relay journeys. It does not conflate package existence with provenance. Do not start before the priority browser admission.

## Actual route and missing ownership check

The first direct owner (run `20261216T022038238Z-38094-rfyp17`) reached admitted source work, then failed module loading because the retained-ready owner imported `requireLocalHubRunHostV1` but its execution owner did not export it. The source-owned function now checks both existing live owner authorities and exact run-to-host identity. A neutral same/foreign/closed membership fixture, SQLite independent oracle, and existing ready tests passed 4/4 (37 assertions); the formerly failing module imports successfully. A fresh direct retry `20261216T022441608Z-8392-d7ote9` is active. No native build or readiness was established by the first attempt.

## XLSX source ownership

The next owner captured source but source admission refused `semio-s-artifact-stdio-xlsx-base-commands` at 270,186 of its 262,144-byte authored boundary (23 of 32 files). The last file exceeded the remaining aggregate budget; it was not a standalone per-file limit. Its commands root redundantly included the existing 15,474-byte anchor-revision source while that source belongs to a distinct commands-dependent crate, and the editor and retained-store tests import that distinct crate. The duplicate module inclusion was removed without increasing any boundary. Ticket neutral fixture and SQLite oracle were red then green; fresh attempt `20261216T023310285Z-8170-6z4ffy` must still prove the full source closure and build.

The owner-fix retry completed snapshot `f4f58118d054`, passed its complete source admission and entered the native Cargo build under the managed broker. At the last observation it was compiling framework value and I/O dependencies; native Hub link, trusted catalog, listener and bilingual verdict remain pending.

## Bounded long-build fallback

The active continuation loaded its original 7,200-second readiness deadline at process start; changing its source does not extend that live deadline. A later cache-preserving managed retry can now set the explicitly bounded `S_HUB_CONTINUATION_READY_SECONDS` to 21,600 seconds; default remains 7,200, values outside 1–21,600 are refused. The supervisor requests the longer bound for a fresh attempt. Neutral vectors and an independent SQLite oracle passed all five cases after the expected initial red. Owner PID/birth/log identity, listener ownership, provenance, health, per-command timeouts and cleanup remain unchanged. No second owner was started and the active build was not interrupted.

## Cache-preserving retry

After approximately 79 minutes, the first admitted Cargo pass hit a 120-second compiler-broker admission tempfail for `unicode_ident`. The outer owner then exited 1; the message identifies this as capacity rather than a Rust compiler error, and telemetry reported 803 unit publications. A fresh, sole direct owner was started in run `20261216T035539320Z-6163-czn9cj` with the six-hour bounded continuation, preserving managed cache and all guards. It has not yet established a published Hub binary or live verdict.

## Serial bounded retry

The warm retry subsequently reported an additional compiler-broker tempfail for `semio_s_artifact_stdio_pdf_model_graphics` after 159 seconds, while the parent was still alive. The future supervisor now sets `CARGO_BUILD_JOBS=1`. The authored `localCargoJobserverTokensV1` bounds the locally admitted jobserver to this positive limit; `openCargoJobPoolV1` recognizes the explicit limit, does not grow the pool, and removes `CARGO_BUILD_JOBS` before passing the owned jobserver to Cargo. Normal compiler and physical-memory admission remain in force. `repo capacity run --cpu=1` alone is not a firm compiler limit because the growth controller can add tokens. Existing local-limit fixture tests the authored limit; the current live pass is not modified or interrupted. Six-hour bounded readiness and exact owner, listener, health and provenance checks stay unchanged.

The warm owner acquired five physical compiler leases despite the desired parallel workload. Source confirms `compileUnitsForHostV1` reads `SEMIO_COMPILER_PARALLELISM` into the actual compiler capacity request; the next supervisor sets it to 1 in addition to the jobserver limit. After coordination, the prior wrapper settled 130; its orphaned exact owner group received SIGTERM and exited, and all its compiler core leases were observed released before restart. Other owners and admission guards were untouched.

The sole serial owner `20261216T041306104Z-85136-6k60w9` captured snapshot `b06c17e0c480`, entered native compilation, and reported `1 of 10 cores planned` and `compiler lease granted 1 of 10 cores`. This directly confirms the physical compiler plan rather than assuming a jobserver-only limit. Source verification, retained cache, readiness, catalog and bilingual handoff remain unchanged; the service is not ready yet.

The serial owner remained active past 46 minutes of Cargo with no repeat capacity tempfail, progressing into OS channel units. Live readiness, trusted catalog and two-user verdict remain pending; its continuation uses the six-hour readiness bound.

## Serial progress sample

At 06:06 UTC, the serial Cargo stream had emitted 706 compiler-artifact frames (81 fresh, 625 nonfresh, 530 distinct package/target identities). These frames are not one-to-one with the 1,619 planned units and do not support a completion percentage or ETA. No `os-hub` target artifact had appeared. A 1,942 MB unit-growth request for plugin runtime operations was queued under the existing 768 MB parent grant; the host sample showed 6,784 MB available and normal pressure. The broker disk sample reported Rust 8.72 GB free and Products 1.63 GB free, both `ok`. Actual binary link, trusted catalog and live journeys remain unproved.

## Decoder capacity observation

The active serial owner reached `semio_plugin_actor_input_decoder`, whose broker requested 4,807 MB above its 768 MB grant (5,575 MB total, up to 15 minutes). This is not safely dismissed based on its short source: the ordinary machine-local compiler ledger includes a comparable host release `lto-off+cgu-1` observation at 5,082,583,696 peak RSS bytes and nine source lines. The host growth gate remains authoritative; no admission estimate or guard was weakened.

## Exact-cut fallback custody

The active serial build owns source cut `b06c17e0c480c62b300217e58bac47a0ed25eb91531864036d6cd74d10a4ba39`; the checkout receipt origin and rows SHA-256 were independently checked. A lightweight `withExistingCheckoutSnapshotV1` hold (session 77907) retains that exact generation, without launching a second Hub. The supervisor can accept a validated `S_HUB_EXACT_SOURCE_CUT` and pass it as the supported final `--source-cut=<digest>` argument after the current owner settles. That route uses stricter retained-source and preview2/catalog validation, which has not yet been executed; it preserves the actual build cut but does not assert equality with the current live tree. Stop the extra hold only after successor acquisition or when no longer needed.

The decoder growth request expired after 15 minutes without a wider grant, but this was not owner termination. The authored scheduler selected its explicit run-alone fallback under the remaining grant, and Cargo emitted a nonfresh `semio_plugin_actor_input_decoder` artifact. The active owner then advanced to the input-wire unit. No successor was launched, and the exact-cut hold remains available.

At 07:17 UTC the active serial owner had emitted 823 Cargo compiler-artifact frames, 104 fresh and 639 distinct package/target identities; no os-hub target artifact had appeared. Since XML it passed ZIP and JSON and reached TXT units. These frames do not establish percentage or ETA. Broker images reported Rust 7.51 GB and Products 1.63 GB free, both ok, while aggregate disk was hard in observe mode and the volume had 22.63 GB free. Trusted catalog had not started; no catalog-specific disk refusal was observed.

At 09:48 UTC the original owner was still compiling; 1,896 Cargo compiler-artifact frames had appeared, 127 fresh, with no os-hub target artifact, trusted staging, or readiness result. This count cannot establish completion against the earlier unit-plan denominator. The held b06c17 exact-cut snapshot permits the supported retained-source successor defined in hub-exact-successor.py, with normal single-core admission, six-hour readiness bound and unchanged strict provenance checks, but that successor catalog route has not yet been proven. No live owner or observer was signaled.
