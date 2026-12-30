# Release stock per event, and the 17 stalled Shooting editor tests

## Observation (diag4)

A result page needs `release_bytes: 2656` to be presented. At that moment the source stock has release 0 because one open claim holds `items/copy/capacity/release = 5 / 1049624 / 16777216 / 536870912`. The fixture's whole release stock is 536870912. Capacity 16 MiB and copy about 1 MiB are the mounted policy's numbers, so the claim is the policy slice of the turn (`native_scope_quantum` = what is left of turn and policy).

## 1. What one real event gets

| Host | Release bytes | Source |
|---|---|---|
| Browser shell (React and WGPU web), per operation admission | 2147483648 | `🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🔣️stock.json`, `operation.grant.maximumReleaseBytes`; handed to `ShardClient` as `originalWorkStock` (`🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts`) |
| Browser guest without a Kernel grant (`OriginalSelfIssuedTurns`, document browser actor child) | 67108864 | `🎭️actor/🎟️retained-turn/🟦️.ts`, `ORIGINAL_SELF_ISSUED_GRANT` |
| Native wasmtime host, self-issued context budget | 67108864 | `🔌️plugin/🖥️host/🧬️component-codec/🎟️retained-turn/🦀️.rs`, `self_issued_context_budget` |
| Native WGPU frame root | 536870912, of which 268435456 reserved for retirement | `📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎟️native-caller/🦀️.rs` |

The browser log line `[original-stock] job N spent … release=16453` shows the real spend is tiny.

## 2. Who claims, and why 1<<29

A receiving scope claims the turn's quantum, which the mounted policy limits to its preparation grant. Its release axis is `MountedOwnerPolicyV1::LARGEST_BUFFER_RELEASE_BYTES = 1 << 29` (`🔌️plugin/🏇️mounted-owner/🦀️.rs`). The docstring of `INTERACTIVE_COMPONENT` still said "1 MiB release", so the constant was raised later; the fixture stock (`🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json`) stayed equal to one claim.

## 3. Conclusion

- Shipped browser host: four policy claims per operation. The fixture is outdated. Its release stock is now the browser's 2147483648. This agrees with the 17 browser journeys passing.
- Open, not verified: the hosts with 64 MiB (both self-issued) and the native frame root (268 MiB of business release) give less than one claim. The claim is bounded by what is left, so it takes all of it, and a page that needs release beside an open claim would stall there. No such stall has been observed or tested. A fix belongs in the product: a receiving scope should leave the floor of a page presentation unclaimed.

## Law: a page beside an open receiving scope

`semio-framework-job-context`, target `original-page-presentation-stock` (rows in `🧪️tests/🪙️page-presentation-stock/🧫️fixtures/🔣️.json`): **passed** at 2147483648, 268435456 and 67108864 release, four receivings each (run `floor3`, 2026-12-29).

Why it does not stall there: the scope the law opens is the automatic receiving share, which takes at most half of a turn (law `receiving-floor.json`), so half of the release stays free. The Shooting editor's claim held the whole 536870912, so the law does not reproduce that claim. It proves the automatic share harmless at all three stocks; it does not prove that the publication path of a typed operation stays presentable at 64 MiB or in the native frame. That remains open.

## The published site and the self-issued path

The published site does not take it. `site-final/🔌️plugin-modules/🎥️shooting/🌉️bridge.js` only defines `class OriginalSelfIssuedTurns` (inside the worker source text) and never constructs it, and nothing in the published folder calls `createBrowserHostActivation`. Only `browserActorModuleSource` (browser-bundle actor modules) constructs it.

## Also found

The job context's test target `original-native-progress` does not compile: `receiving-floor.rs` calls `with_native_receiving_scoped_test`, which no longer exists.

## Disproved

Funding a successor event stock in the settle loop (`fixture_succeed_event_stock`) changed nothing (run editor5, identical retained counts); reverted.

## Proof for the fixture (2026-12-29, 11:49)

`caller.json` is embedded with `include_str!` and parsed at run time. In a copy of the editor test program of run editor5 the release number was changed from 536870912 to 2147483648 (one place), nothing else: 114 of 114 pass, before 97 of 114. editor5 also held the later reverted successor-stock step, which had changed nothing.
