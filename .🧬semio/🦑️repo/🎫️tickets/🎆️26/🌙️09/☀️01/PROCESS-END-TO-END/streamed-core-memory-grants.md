# Process browser core boot and release checks

## Browser core loading

The Process browser boot path now supplies the original, gzip-decoded, or packed core stream to the WebAssembly engine. The transform consumes the core preamble and section headers progressively, copies only the memory declaration when applying the grant, and returns all other core bytes unchanged. The source lock is released on completion, failure, and cancellation. The previous grant path materialized the complete decoded core before it could compile. The archived site contained a decoded core of about 336 MB. This work removes the JavaScript whole-core buffer on the changed paths. A fresh deployed startup and peak-memory measurement remains pending.

Page and shard worker caches now identify a compiled core by served URL and exact activation memory grant. The activation retains its grant so a worker reply is recorded under the grant that was actually sent. The page seeds only the requested grant. Concurrent activations with the same grant still share the pending compilation. Uncapped activations and different caps compile their own core, preventing a previously compiled larger cap from carrying over to another activation.

## Verification

- Streaming regression failed before implementation in `20261227T044648405Z-67687-679pnc`. A source read-lock leak was reproduced in `20261227T045047828Z-74126-kdgmak`. The corrected combined core, grant-cache, and generated-worker suites passed 24 tests and 98 assertions in `20261227T045550083Z-81995-ptz5s3`.
- The cache fixture failed before the change in `20261227T045508798Z-80917-jovttt`. Ajv validated the language-neutral cache fixture, and independent Node V8 verified both capped memories and the uncapped memory in `20261227T045645746Z-83544-r5mp5b`. The earlier independent stream fixture check was `20261227T045127048Z-75079-spihol`.
- The current Process source suite passed 37 tests and 2,306 assertions across 16 files, `20261227T045617745Z-82891-jubjp5`.

## Release artifact

- `repo dev playground process3d react release` reached generated staging with zero preflight refusals and 80 warnings. The stage stopped at `playground:stage:generated` because the selected runner reads host-capacity format 10 while an active native grant is format 11. The ordinary launch can now repair its stale descriptor after authoritative preflight. Explicit checks and serve-existing launches still enforce descriptor freshness. See [descriptor readmission](playground-descriptor-readmission.md).
- The canonical `@semio-tech/framework-os-dev:build-process3d-react-release` repo MCP run `20261227T045706486Z-83975-eubavg` reproduced the format mismatch during live promotion. Its fallback sealed group lacked the task kernel. The independent [capacity rollout audit](capacity-format-rollout.md) verified the installed Native generation manifest and explains the coordination required for the selected TypeScript reader and capacity custody.
- The Pages checkout was clean on `⛳wip` against `origin/⛳wip` in `20261227T045611243Z-82762-odkmk8`. A new release artifact, fresh native/browser acceptance, and Pages staging remain pending.

The repeat combined browser suites including the malformed-grant regression passed 25 tests and 100 assertions in `20261227T045906911Z-87599-3vq042`. The regression first reproduced the collision with an uncapped module in `20261227T045848255Z-87208-w5fo5q`.

The fleet store became reachable during the follow-up. The remote release request `20261227T045940035Z-88727-pzrzxw` stopped before worker selection because the local replica cut did not belong to a usable generation. The separate remote graph probe `20261227T045930106Z-88429-beldp4` reached worker selection and reported no eligible host with its required 6,144 MB headroom. It produced no build artifact.

The plain and gzip rejection cases reproduce a leaked fetched-body lock before the cleanup in `20261227T050052908Z-90655-d0zea1`. Individual and packed memory-granted core compilation now share the streaming compiler and its error cleanup. The focused run `20261227T050159286Z-92766-pu7mzf` passed 31 tests and 119 assertions. It includes the migrated original grant tests and verifies the authored behavior that a larger host grant can grow past the linker's default maximum.

Node V8 independently exercised the TypeScript stream paths with the same neutral payload fixture in `20261227T050242392Z-94010-qp47w9`. It compiled the plain and gzip forms, enforced their resulting memory caps, and verified that both rejected requests cancelled and released their sources.

The background reinstall spawned at 05:03 and failed in its TypeScript recovery command `20261227T050358647Z-96387-2kefrz` with the same format-11 versus format-10 refusal and exit 75. Its supervisor categorized that exit as a capacity retry. The native status snapshot continued to show the live `fleet:worker-status serve` grant, so the retries provided no evidence of a compatible runner or candidate.

## Concurrent browser actors

Concurrent actor activation now allocates its generation after asynchronous admission, immediately before dispatch, so worker message order and activation generation order agree. The owner fences overlapping attempts for the same actor and returns an admitted lease if generation exhaustion prevents posting. This also keeps page-held compiled seeds associated with independent generations. The [activation audit](browser-streaming-activation-audit.md) records the duplicate-generation reproduction and independent SQLite ordering checks. The integrated browser and shard suite `20261227T050335849Z-95580-neez5h` passed 51 tests and 186 assertions across 15 files. A separate post-admission failure case was reproduced after that verification and is being evaluated against the worker's source-close custody protocol.

The activation owner now uses the transport's successful-post callback to return an Original admission and clear its exact activation when posting fails locally. It preserves any preassigned route and allows retry. It keeps posted admissions under worker custody until a valid close proof is available. The final integrated run `20261227T050653764Z-2145-zgohcw` passed 54 tests and 196 assertions across 15 files. Worker-side activation failure still needs an exact closure receipt from the worker before a posted admission can be returned. The [activation audit](browser-streaming-activation-audit.md) records this remaining issue.
