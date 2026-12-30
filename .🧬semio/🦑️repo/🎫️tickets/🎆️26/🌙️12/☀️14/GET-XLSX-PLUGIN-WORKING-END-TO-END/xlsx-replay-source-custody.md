# Store replay source custody

The native XLSX test reached OS store backbone compilation but found missing mounted replay modules. The current backbone source SHA-256 was `2bb14f06c9e8003a66813c5c95087f0f893ccf7703a050ee7f24593d732eccae` locally and on g1-m17, m18, m20 and m22. The exact parent replay test file SHA-256 `5c3d9cb9f3e4badcadbf06925d17ca2943c32764e36bcd6e8d7f4388d39511fc` matched local, m17, m20 and m22. The lifted engine mount SHA-256 `656a87d003400de813426cbd5f9c172b0490f55af9b603933a19b97cf8f34c4d` matched local, m17 and m20; m18 and m22 differed.

Three independent read-only mesh responses, rechecked immediately before publication, agreed byte-for-byte on the following missing backbone files:

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| replay-source.rs | 8,155 | `e04cf53da7b087493c87079439ba43e5d66be44b8551b044f834f1ac3482f055` |
| replay-large-source.rs | 8,699 | `aad8bb21c22e893e18cdd926a81380da2ae80770825aa113197c155dd7961bc3` |

After checking both exact paths were unclaimed and absent, this worker claimed them and, as explicitly directed by the coordinator, verified the three peer payloads, byte counts and hashes. The local backbone hash was checked again immediately before publication. Each verified temporary file was created under ticket-generated storage on the same filesystem and linked to its destination with an atomic absent-only operation. Both post-publication readbacks matched the peer hashes and sizes; temporary files were removed and claims released as fixed. No source was overwritten.

The ordinary replay module is actively claimed by `codex-dwg-replay-module`. g1-m17 and m20 agree on one 7,060-byte SHA `2175bb9b8d0369a92f11f41722b9a8af709299b0114c6c48d21d012fd898c814`, but m18 and m22 have different versions. The lifted parent replay probe remains under adjacent active ownership and g1-m17/m20 provide differing implementations. Its test fixture is absent locally, though identical peer copies were observed on m18 and m20. Those disputed or owned files were not recovered or changed.

These checks establish byte custody only. They do not prove that the recovered modules compile with the present workspace, that the remaining missing modules are resolved, or that a native XLSX release succeeds. A fresh complete source cut and the owner-specific native tests remain required.

## Current release dependency

At 13:17 UTC the two recovered files still matched the hashes above. The ordinary backbone module, lifted parent replay probe and its neutral test fixture were still absent locally. The ordinary module and its test remained claimed by `codex-dwg-replay-module`, last refreshed at 12:15:25 UTC; the adjacent store-core probe remained claimed by `01a2b482-2522-7af2-b8f9-40dc9507d58a`, last refreshed at 12:24:49 UTC. The repository claim help states a two-hour expiration without refresh; a claim is advisory and does not prove a running process.

The XLSX alternate component has a direct dependency on `semio-hub-stdio-xlsx-apps`, whose manifest requires `semio-os-kernel`. The kernel manifest directly requires both `semio-os-store-backbone` and `semio-os-store-engine`. The backbone unconditionally mounts `replay-ordinary.rs`; the engine unconditionally mounts its lifted store, which unconditionally mounts `🔏️replay-probe/🦀️.rs`. Both missing Rust files therefore block a fresh ordinary release compile regardless of the test fixture. `parent-replay-probe.json` is consumed by a test source and is separately required to run that test, not to compile the normal component release. The hub lockfile dependency graph corroborates both paths; no full Cargo or browser build was started by this audit.

## Peer lineage and compatibility

The g1-m17 DWG ticket states that its `2175bb9…` ordinary module and `34899f…` ordinary test were themselves restored from g1-m18 under claims, with structural checks only and no Rust compile or behavioral test. The matching g1-m20 bytes therefore do not establish independent validation. The same ticket says its `d2e9…` lifted probe was restored from g1-m18 and was not built. Its later source-split design says no mechanically safe narrow split was proven or landed: the probe depends on Store-owned private fields, issuer and return operations.

The g1-m17/m20 ordinary module uses a borrowed byte slice, a lifetime-bound document and `ready()` / `advance(effect)`. The local parent replay test expects a source-authority view passed into admission, ready and advance. The newer m18/m22 ordinary files implement that view-based interface and share an 8,364-byte ordinary test file, but differ: the m18 version extracts public demand and work quotation helpers that m22 leaves inline. No passing peer build or test receipt was found for either version.

The g1-m17 probe takes a lifetime-bound `RetainedCommittedEditSearch` and calls Store search methods without an incoming envelope. Local source defines that search without a lifetime and requires the incoming envelope for both advance and key read, so this older probe is incompatible with current local signatures. The g1-m20 probe uses the newer incoming-envelope identity, but takes search by value while the current test passes a mutable optional search and asserts ownership survives refusal. No compiled receipt establishes compatibility of the m20 probe with the local closure.

Observed source modification times: m17 ordinary 12:15:43 UTC, m20 matching ordinary 12:18:37; m17 probe 12:18:46, m20 probe 12:23:11; m22 newer ordinary 12:58:31 and m18 newer ordinary 12:59:56. A modification timestamp or replicated content is not proof of authorship, active progress or a successful build. At 13:16 the ordinary claim had not refreshed since 12:15 and the adjacent core probe claim since 12:24; they remained within the documented two-hour TTL. The fleet view checked did not attribute a running process to either exact claim, so active work remains unverified rather than disproven. No contested source was copied in this comparison.

## Current owner publication at 13:25 UTC

The shared owner changed the lifted engine and parent test at 13:21 UTC. The prior lifted replay-probe mount was removed; the engine now reexports and delegates through `semio_os_store_engine_derived::ParentReplayProbeFactory`. The current derived root unconditionally mounts `🔏️replay-probe/🦀️.rs`, which is absent locally. The current test asks the factory to preserve its optional search on capacity or fuel refusal, verifies funded birth against the factory quotation and eventual paid release, and steps the probe through Store-owned derived views. This supersedes the older by-value adaptation described above.

A bounded read-only check of g1-m17, m18, m20 and m22 found all four peers and local agree on derived root SHA `7e587560f9a5331009f7e2e558a747c038b2680d9dcdab4e1f4be515d3021076`, lifted caller SHA `56d13c8651ddd2716a879c4e9320f878209cc4b93eba1484314129df48f9ffc8`, and parent test SHA `3fe72568eeb32104fd73e2b721018e0bb3143d5f089f3d2b7b1bbe9c55444406`. Only m18 exposed the new 19,718-byte derived provider SHA `d90932f152f9431940dcd5194ac69820798ed53ef019c67a5bbd8a9926362634`; the other three peers and local reported it missing. Ordinary source remained divergent: m17 and m20 had `2175bb9…`, m22 had `86931294…`, and m18 had a further changed 11,803-byte version `8a44a7dce923a6a93847df7b02ca365ffcc108d5000371f4b4597eccf67a97e7`. No peer build receipt for a matching full set was established.

A current scan of 639 literal store path mounts found exactly two absent targets: backbone `replay-ordinary.rs` and derived replay `🔏️replay-probe/🦀️.rs`. Both are unconditionally mounted in the current release dependency closure; the old lifted missing path is no longer a blocker. The parent test fixture remains a separate test-only input. The scan does not cover implicit or generated modules and is not a Cargo check. No contested source was copied and no build was started.

## Derived provider recovery

The ordinary source appeared locally before the earlier bundle publication. Its 11,815-byte SHA `1f32be3a06efb6a71fd9c31b9f75eb5dc1130e96c20b5405503a87ef0d8fbd65` differed from the m18 version only by using the existing `semio_os_spr::io::binary::OriginalWireSourceIdentity` import. It was preserved; no SPR facade edit was needed.

On explicit coordinator instruction, a fresh g1-m18 read was checked against the current derived root and lifted caller hashes, and the same provider and nested factory hashes as the preceding peer check. Their imported identity definition, replication facade, StoreLog, search, history source, operation comparison, causal batch decoder and allocation effect sources were compared to the local versions; the checked API owners matched. The provider admits the optional search only after funding and fallible key checks; the factory supplies the caller-facing paid capacity contract. This is a static compatibility review, not a compiled proof.

After checking absent targets and claiming both, verified peer bytes were staged on the same filesystem under ticket-generated storage. The nested factory was linked first, then the provider, with atomic absent-only links. Local caller and ordinary hashes were checked immediately before publication; both destination hashes and sizes were verified after. The claims were released as fixed. No tests or fixture were copied.

| Recovered file | Bytes | SHA-256 |
| --- | ---: | --- |
| `🔭️derived-replay/🔏️replay-probe/🦀️.rs` | 19,718 | `d90932f152f9431940dcd5194ac69820798ed53ef019c67a5bbd8a9926362634` |
| `🔭️derived-replay/🔏️replay-probe/🏭️factory/🦀️.rs` | 4,965 | `1277d1d91b369faddac67b65048ee4d32091dcaddbed601af8c71b593768bd20` |

A subsequent read-only scan of 641 literal Store module mounts found only `backbone/replay-ordinary-test.rs` missing, immediately guarded by `#[cfg(test)]`. The parent replay fixture is also test-only and was not copied. The scan does not cover implicit or generated modules. No matching peer compile receipt was available, and no new build was started.
