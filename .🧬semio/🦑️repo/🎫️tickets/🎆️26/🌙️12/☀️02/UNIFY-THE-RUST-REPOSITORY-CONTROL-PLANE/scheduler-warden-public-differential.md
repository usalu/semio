# Public scheduler Warden shedding differential

`verify-scheduler-warden-public.mjs` creates separate private scheduler checkpoints and Warden records for a real TypeScript writer and each frozen CLI. The checkpoint contains one running and one queued, otherwise admissible job; the recorded runner is the live fixture process with its actual process birth. Each public CLI performs `scheduler cancel unrelated-ticket`, so the native scheduler transaction ticks without mutating either fixture job directly. The script confirms native scheduler selection from the real CLI profile, inspects the physical event journal, and validates every Warden state with Ajv against the authored State schema. Warden states are synthetic private files; no host Warden or process suspension is changed.

| Private Warden state | TypeScript reference starts queued job | 42f predecessor | 1e9c and 2273 successors |
| --- | --- | --- | --- |
| Fresh danger and hold | No | Yes | No |
| Fresh guard, hold and suspended subject | No | Yes | No |
| Stale danger | Yes | Yes | Yes |
| Fresh calm | Yes | Yes | Yes |

Both successors match the retained reference; the predecessor reproducibly starts work under fresh shedding. All use distinct temporary stores. The predecessor first safely declined native routing on the current live source because its compiled host schema differed; that fallback was not counted as evidence. The test subsequently used actual checkout `.cache/s/6eb4b878316c` for 42f and live source for the successors. It checked the physical host and scheduler schema bytes are present verbatim in each frozen binary, and hashes the three source inputs before/after. Old host schema SHA `a298f14bb1223b53f3b23cd6b3957f742a949d5f6bad34108c6dd50cc69ad6ce`; current host schema `92e601e8e91d31c80ae7c28806bdff67aaaf8b9b2837da886a038edc87c8378e`. Both roots use scheduler schema `d55cb525cba470d68a295e090cf21676a4beadca312c753fc39c83c0ba3cc816` and build policy `ba9f541701eb44eee892ef57484e9ed36418fefe358b5b5241496d638726e52a`. The public native route independently checks its compiled policy against the selected root.

Subjects: predecessor `42f9919f5059744bbf858119ecfbf25fc3cff92c0548b883c6fd4514b4bcba98`, successors `1e9c6827db1539cde63dc5e13f5149036a9951f4c06c41b82193ec0cd5b85c75` and `2273bc2800556e1891cfe0e75139bb59bf183b4b68a4d878ad948cf5e7280651`. The fixture’s actual public process test ran on macOS only; it does not establish Linux or Windows runtime parity. Run with `SEMIO_PROOF_OLD_ROOT=.cache/s/6eb4b878316c repo --lang=en tools exec --light bun -- <ticket>/verify-scheduler-warden-public.mjs <old-repo> <new-repo>` while both source roots and matching inputs remain available.
