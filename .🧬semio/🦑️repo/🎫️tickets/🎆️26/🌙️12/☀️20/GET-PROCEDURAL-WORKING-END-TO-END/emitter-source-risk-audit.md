# Emitter source risk audit

The descriptor emitter compilation index at `.cache/b/p/m/browser/prototype/tools/descriptor-emitter/darwin/compilation/index.json` records origin d33465491393. Comparing its file hashes with sealed a04308f4affe reproduced exactly ten changed files (`20261220T124159865Z-50969-l3p85o`):

- `🧰️framework/🔨️modules/🌱️value/📽️projection/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🎮️command/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/abort.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/checkout.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`

All explicit source/include paths in these files and the newly declared projection test exist in the sealed cut. The changed mutation diff relocates rather than removes ListDeltaView; new retained-list exports exist in the referenced module. The new JSON paged module exists and its bridge types are reexported by json-core. Checked store replay calls use the new three-argument receiving signature. Projection manifest change adds only a test target, not a dependency. This source audit found no definite additional compile blocker; it does not replace the required emitter rebuild. The previous cut path itself was no longer present, so old contents came from receipt-addressed blobs. No source was changed or compiled.

## Current live source versus a04308f4affe publication

The current retained compilation index records origin `a04308f4affe`. Read-only comparison `20261220T142753011Z-53835-8ihgm8` hashed 2,541 indexed workspace files against live: 17 differ and none are missing. This is a raw comparison, not a reproduction of the normal freshness check or its exclusions, and live can change concurrently. The decoded command-owner source is indexed and unchanged. The paged-parent provider and runtime custody manifest are absent from this emitter index, so the exact archive changes associated with the pinned Wasm errors are not themselves changed indexed inputs. Other changes could make the emitter stale; index absence alone does not establish a newly changed Cargo closure. No compile, mount, or receipt mutation was performed.

## Retained projection and mutation preflight

Read-only source comparison `20261220T152704333Z-18710-lxk3dm` found the shared typed projection macro is now defined with `#[macro_export]`, its referenced projection/clone names exist and the value reexport is nominally resolved. The new shared-root module exists; its implementation method names match the current `SnapshotProjectionCursor` trait (`20261220T152718274Z-19080-cfcjrr`). Shared clone change was a local variable rename; typed-root change was import ordering; list-plan was largely formatting; patch macro uses its renamed `patch_source` consistently in the inspected diff. The production retained mutation manifest dependencies for the diagnostic split and native decode loan exist and appear in root Cargo.lock (`20261220T152741087Z-19679-r8wf9e`). No definite nominal blocker found in this scoped inspection. It is not a Rust typecheck or runtime proof; the parent reports corrected cut `e353c4b5c982` matches critical projection and archive files.

## Paged archive versus emitter production closure at 7adacf62dfb3

The cut’s semio-plugin-describe production manifest uses the owned interpreter and does not directly declare the plugin host; semio-os-kernel is a dev dependency. A raw Cargo.lock traversal reaches semio-plugin-document-media only through that dev dependency and therefore is not an emitter-build proof. A conservative manifest graph traversal of all 5602 parseable Cargo manifests, including normal, build, target-specific and optional dependencies and all workspace package aliases, excluding only dev dependencies, found 401 reachable names from semio-plugin-describe and did not reach semio-plugin-document-media; no semio dependency name was unresolved (20261220T174641370Z-38884-l8a91o). This is an over-approximation rather than Cargo feature-resolved metadata, strengthening the absence result.

The cut’s workspace Rust source scan found the sole paged-parent.rs include in semio-plugin-document-media’s document root (20261220T174713605Z-40093-dg7psa). The earlier emitter compilation index excluded that file. These combined observations support completing the native emitter prerequisite separately; the selected Procedural guest model must still use a source cut containing the live archive type annotations. No build or source edit was made.

### Archive recovery factory in ce72 fallback

Read-only inspection of `/Users/ueli/.l/3f08/c/ce72c81b301f`: the plugin reactor runtime command custody `🛂️manifest/🦀️.rs:219` accepts a factory returning `Result<Box<dyn OriginalArchiveAbandon>, OriginalTurnFailure>`. Its sole plugin-exchange caller (`🔀️plugin-exchange/🦀️.rs:302`) returns `Ok(Box::new(...))` and obtains its cell using `runtime_instance_cell(...) ?`. The helper exists in the same cut at `🧰️ops/🛡️wire-limits/🦀️.rs:21`, returns `Result<Arc<RuntimeAppCell<PA>>, Fault>`, and job failure `⚠️failure/🦀️.rs:134` implements conversion from `Fault` to `OriginalTurnFailure`. Current live manifest instead accepts an infallible boxed factory, paired with the sole live exchange caller at line 305, which performs fallible instance lookup first. Both source cohorts are consistent on this signature; this inspection does not establish full compilation or exclude unrelated defects. No sources or cut files were changed.

### ce72 guest dependency source preflight

Compared live and `/Users/ueli/.l/3f08/c/ce72c81b301f` bidirectionally for `*.rs`, `*.toml`, and `*.lock` throughout `🧰️framework` and `✏️s/🔌️plugins/🌀️procedural`, as well as root `Cargo.toml` and `Cargo.lock` (repo tool runs `20261220T183708866Z-89936-bey7j8` and `20261220T183731269Z-90594-xpy2bc`). Nine framework paths differed: seven in Repo shared-worktree replica/tiers and the archive custody manifest and exchange pair audited immediately above. No Procedural source or manifest, framework manifest or lock, or root Cargo manifest or lock differed. In particular OS Flow/store/SPR/I/O and framework job/value/document/runtime had no changes. No additional changed-path provider, type, or lock defect was identified; source comparison is not compilation proof. No source was copied into the ticket.
