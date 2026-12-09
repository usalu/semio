# Disjoint Native Lease Client Cutover

The TypeScript headroom client now invokes `repo cache cargo-unit-hashes-lease --store=... --language=...`, while retaining the existing JSON-lines admission, cancellation and release protocol. The previously verified active generation accepts the dedicated endpoint; a malformed-only probe returned its exact invalid-request event before admission in run `20261209T073627137Z-64281-bj95os`. A process that already captured older TypeScript or inherited an old binary is not changed by this source edit. A binary without the dedicated endpoint cannot interpret this new invocation as `cache gc`.

The native parser rejects the former `gc --lease` spelling and its equals form. A frontend check refuses these forms before native-handler selection, promotion fallback or generic script handoff, and the cache native handler independently refuses them before collection. The guard checks the actual cache subcommand rather than arguments of an unrelated command. The dedicated route remains separate and keeps its unavailable protocol refusal. These native source changes require a subsequent build and installation before they affect an installed process; the current installed generation was not changed by this task.

The mounted client argument regression failed before implementation in run `20261209T073822509Z-71510-fad9lz`. After the change, four client tests passed with 20 assertions in run `20261209T074359317Z-93370-fa0v3p`. A shared JSON route fixture and independent Python oracle passed nine cases in run `20261209T074359313Z-93368-ykcs7y`; matching Rust parser, native handler and frontend guard regressions are added but were not compiled or executed. A static source-order check confirmed the frontend guard precedes native/script dispatch and the handler guard precedes its route. A requested Rust formatter check could not run because rustfmt is not installed for the available stable toolchain; no component was installed. No build, installation, valid lease or live collection was started.

Changed files:

- `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🎟️lease/🟦️.ts` and its `🧪️tests/🟦️.ts`.
- `🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🦀️.rs`, `🎟️lease/🦀️.rs`, `🧪️tests/🦀️.rs`, and `🧪️tests/🧫️fixtures/lease-route.json`.
- `🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs`.
- `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs` and `⌨️cli/🚪️entrypoint/🦀️.rs`.
- The ticket route fixture and Python oracle were updated together for the equals-form refusal.

The first four paths are relative to the repository product library; the last two are relative to the repo product modules. The existing active generation still has its older parser, so the source-level old-route rejection is not deployed or proven by the malformed dedicated-route probe.
