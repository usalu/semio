# Current native descriptor freshness gates

Recorded 2026-12-04 08:25 CET.

The native Process test executed `descriptor_is_fresh` exactly once on root `f7ca1cbc68d9`. Cargo exited 101 because the assembled descriptor differed from the committed descriptor on that held checkout. Its binary descriptor was `43374e7e061bc78d95c40af570c98559ca9cf19592df346b2aec2fa4572ad046`, the older version. The V9 browser source and the current checkout both carry `fc5ed43ed129441379a411ce7ca334bbfb489fa0309310bec841549e2c25320e`. Their JSON bytes also match. The stale test result only establishes the result on its captured tree.

The existing native Process test executable is retained. A managed emission-only run in session 44743 will write its assembled descriptor pair to a separate ticket directory. The current Process strict freshness test in session 6390 independently entered source capture. It still needs a matching current native result.

The Demonstrator test on the earlier captured input also ran and failed its stale assertion. Its cached test binary no longer exists. The fresh exact Demonstrator test entered strict source capture in session 29164. Only the fresh result can justify replacing the installed Demonstrator pair.

The descriptor controller now reads only appended log text while the child runs and checks the final receipt for a live-tree fallback. The latter closes the interval between the last poll and process exit. Three focused tests passed. The portable receipt cases agree with an independent SQLite check on coherent success, a fast fallback, absent and ambiguous roots, and a failed native test. The Process controller was already running when the check landed, so its final log needs the same independent receipt verification.

## Fresh Process recapture · 08:26 CET

The strict Process request exited 1 when the source snapshot could not be made consistent. Cargo did not start. The descriptor controller now retries only the explicit pre-execution snapshot refusal, with at most three captures and a separate log for every discarded attempt. An actual test failure terminates immediately. Four focused tests passed, including successful recapture, exhausting the allowed captures, and preserving exit 101 without retry. The replacement Process request in session 14829 entered strict capture. Demonstrator stays with its existing live capture.

The native Viewer moved beyond scheduler admission and completed source admission for all 977 selected units, with 8,085 files observed. The archive test verdict remains pending. The dev launcher still has no listening socket.

## Both strict captures sealed · 08:30 CET

Process sealed `a782b83a18f3` with 178,307 files. Its held binary descriptor and JSON match the current checkout exactly. The binary SHA-256 is `fc5ed43ed129441379a411ce7ca334bbfb489fa0309310bec841549e2c25320e`. Demonstrator sealed `56759708feeb` with 178,306 files. Its held binary descriptor and JSON also match the checkout, with binary SHA-256 `657dd3639017c1a11ac13b32ddf79c89383398c688123787b4f9e9dc61943e39`. These checks read both actual held roots through their issued receipts. Neither exact native freshness law has settled on these roots.

The repository audit found no supported command for transferring the V9 held lease to an arbitrary native descriptor test. The tests use normal managed strict capture.

## Demonstrator runner recovery

The strict Demonstrator attempt on 56759708feeb ended after the scheduler lost its runner. The terminal witness shows exit 1, zero named tests and a valid=false verdict. The prior owner was gone. A new exact Demonstrator descriptor_is_fresh run began under demonstrator-descriptor-current-d1204-retry. Its caller requires a consistent fresh managed snapshot, exactly one named pass and a single snapshot identity. The separate current Process recapture and Process3D workspace run remain live.

The Demonstrator retry sealed managed snapshot 4eba2fdb81b9 with 178,424 files. Its frozen descriptor pack and JSON are byte-identical to their live authored counterparts. The pack hash is 657dd3639017c1a11ac13b32ddf79c89383398c688123787b4f9e9dc61943e39. The retry still owes the native assembled descriptor comparison.
