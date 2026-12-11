# Promotion Import and Entry Audit

The Vitest declaration function resides in `🏗️build/🔬️test-file/🧪️vitest/🟦️.ts`. The test-file suite and frozen snapshot scope imported the retired `📍️declarations` path; both now import the canonical module. Promotion run 20261211T032233814Z-71210-a1mnrl passed those imports.

The browser component bridge source has two computed URL sites in its generated browser source: `versionedUrl(path)` and `contentAddressedCoreUrl(name)`. Both refer to generated assets. The authorizer schema's data-covered count for that specific owner is now two.

Focused `repo test-file` run 20261211T032228284Z-71164-x66w2k loaded the suite and reported 46 passing and six failing tests against source snapshot sha256:38c91ab5c003. Failures covered missing fixture files, foreign config selection, an expected suite list missing native-jobserver, and refusal text mismatches. Two source files changed during the run, so results describe that snapshot only.

Promotion run 20261211T032400344Z-72558-s4gzig passed and sealed generation 7e2223bf3cf5, confirming both blockers were cleared.

## Cache partition refusal

Installer run 20261211T032633805Z-75423-c07dgt captured source 0d1979ca61ae and failed with reference c39b1cac. Independent Ajv validation of both the captured and live budget policy found `/elastic/rust/maximumBytes` at 128 GiB exceeding the elastic rule schema bound of 32 GiB. Runtime image limits differ by platform: 32 GiB on Darwin, 128 GiB on Linux, and 64 GiB on Windows. The elastic rule schema bound was raised to 128 GiB, leaving runtime platform limits, policy targets, and existing image receipts intact. Ajv accepts the authored policy and rejects 128 GiB plus one byte.

Focused `repo test-file` run 20261211T033452165Z-81675-hbovoz passed all 28 storage-budget tests (2,636 assertions), including independent validators, platform image caps, and existing image receipts. The 3,295 source files used remained unchanged during the run; snapshot sha256:ab3fbcc52abc.

## Graph Relief Export

The resident service and an existing collector test referenced `relieveFullGraphImageV1`, absent from the live launcher and all seven inspected captured sources. Current-branch history search found no prior implementation. The launcher now exports emergency graph-only relief using the existing collector command and admission route; concurrent resident requests share the operation, empty successful collections back off, and a retry is permitted only after measured free bytes increase. The child process receives the initiating request cancellation signal.

Before the change, focused run 20261211T034100636Z-87918-rioppo failed the relief test because the export was absent, and a separate test reached a fenced live store. A second run, 20261211T034204875Z-89039-jqidx6, still used the old launcher in its source snapshot and repeated those failures; it does not verify the live change. Typecheck run 20261211T034301381Z-90132-qsiefm refused the source path as outside its captured checkout.

Bounded live-path fallback `repo tools exec --light bun -- test … --test-name-pattern` run 20261211T034349964Z-90987-gvox86 passed the emergency relief test (10 assertions). The live launcher was reread afterwards and still exports both required names.

A focused cancellation regression was added: an aborted collection leaves no backoff and permits a later successful retry. Live-path run 20261211T034411992Z-91388-mo0ulb passed all four assertions.

## Promotion Policy Seam

The live promotion implementation added module-companion quiescence and schema-reference validation, but its policy JSON, closed schema and TypeScript type lacked `moduleCompanions`, `moduleQuietMilliseconds`, and the bilingual `schemaUnresolved` diagnostic. A focused live test reproduced the missing array before repair. The schema, policy and type now declare these fields; the companion names are `🧬️schema` and `📖️texts` and the quiet interval matches the existing 1500 ms settle interval. Focused run 20261211T034910215Z-96071-5gg75t passed nine assertions, including Ajv schema validation and real promotion functions. A new implementation promotion must capture these files before the sealed tool uses them.

## Graph-Free Cargo Dependency Recovery

The recovery frontend now accepts only `run workspace:deps-cargo --exclude-dependencies` (or its explicit true spelling) after the root project declaration validates against the exact closed target, with no dependency edges. It uses the original invocation, network selection, issued resource phase and `NativeDependenciesScript.runWithControl`; it selects the existing dependency capacity class, including its 2304 MiB minimum. Other targets and flags keep their ordinary route.

The focused live suite passed three tests and 33 assertions: SQLite and Ajv verify exact selection and mutated target refusals; the real recovery executor preserves Original, online/offline authority and cancellation; capacity test verifies no graph planning and the declared grant. The existing recovery fixture also passed 220 assertions. No full Cargo or installation job was started. A new implementation promotion must capture these files before a canary.

## Embedded Scheduler Membership

The graph-free Cargo canary reached native preparation and refused the embedded compiler scheduler because its `Cargo.toml` explicitly names the repository root workspace, but the root `members` and `member-manifests` omitted it. The CLI has a direct path dependency on that package; three inspected captured source snapshots had the same omission. Root `Cargo.toml` now names this one member and its one literal manifest, without broadening the existing Rust glob. Cargo.lock already contains the scheduler package. A focused regression failed before repair and passed afterward, using Bun TOML parsing, an independent SQLite membership check, and the actual Cargo owner and member resolver. No full Cargo job was started.

## Recovery Route Reconciliation

The later live tree retained the dependency owner port, capacity selector and tests, but lost the recovery selector, dispatch, type variants and schema declarations. The exact previously successful sealed generation a60965dca3d2 held those sections. They were reconciled into the current files without restoring whole files. The focused live recovery suite failed all three tests before reconciliation and passed all three afterward (33 assertions); the live selector, schema, owner port and capacity selector were reread and present. A new implementation promotion and source capture are required.

## Generator Receipt Schema

The generator receipt owner imports `🧬️schema/🔣️.json`, absent from the live tree, eight source snapshots and 92 retained implementation snapshots; no tracked history or conflict record supplied a canonical copy. Following the owner’s documented NUL/LF digest framing and the nearby verdict-reuse bound, the newly authored schema uses a machine-local `.cache/f/generator-receipts` directory, a 512-file / 32 MiB hash bound, a 64 KiB receipt bound, a closed versioned receipt with SHA-256 fields and English/German text. The focused live test failed on the missing import before creation and passed eight assertions after creation (run 20261211T042550421Z-39479-ha2i6k), with Ajv receipt checks and an independent SQLite framing oracle. The owner was reread and remained unchanged. This policy was newly authored; it is not a recovered historical schema.
