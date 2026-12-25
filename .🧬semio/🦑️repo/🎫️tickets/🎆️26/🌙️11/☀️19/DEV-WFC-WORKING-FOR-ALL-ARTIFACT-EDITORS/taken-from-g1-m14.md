# 📥️ Files taken unchanged from g1-m14, 23 December 04:40–05:05

g1-m14 published the users of a framework change (history load, chunked state read, clipboard emit, child slots, composed
results on demand) before their definitions. These files were taken over unchanged so that the plugin framework compiles.
Backups of the replaced versions: `~/.cache/semio-backup-20261222/m14/`.

By hand: the three constants `INFERENCE_ARTIFACT_PACK_MEMBER`, `INFERENCE_DOCUMENT_DEPENDENCY` and
`INFERENCE_MEMBER_TOO_LARGE` stand beside the old ones in `manifest/contribution`; `plugin` re-exports `SharedWorkActorSlot`
and `SharedWorkPortPoll`.

Left out: the inference switch of g1-m14, which removes `INFERENCE_ARTIFACT_PACK_BASE64` and `ArtifactDocumentPayload` while
the wfc editors, flow brep, process3d and generation3d still use them.

- `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📥️load/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/📡️replication/🔗️causal/🧪️tests/🧫️fixtures/🧫️history-load/🔣️.json`
- `🧰️framework/🔨️modules/📡️replication/🧪️tests/🧪️history-load/🟦️.ts`
- `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️package-descriptor-value-codec/🦀️.rs`
- `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🪆️child-slot.json`
- `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🪆️child-slot/🦀️.rs`
- `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧭️layout-and-action-resolution/🦀️.rs`
- `🧰️framework/🔨️modules/🛂️manifest/🧾️plugin-manifest/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📨️app-command/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🪪️descriptor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/📥️admission/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🔌️program/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/⏯️tool-run/🤝️actor-subscription/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/⏯️tool-run/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/root.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📦️packages/🦀️rust/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️app-router/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️opening-resolver/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️plugin-graph/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛂️describe/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛂️describe/🧪️tests/🔬️example-assets/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/📥️staging/⏪️time-travel/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/📥️staging/📨️dispatch/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/📥️staging/🤝️group/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/📥️staging/🧱️components/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📜️history/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪝️tests-12-2/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🖼️image/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧊️mesh/🦀️.rs`
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/📮️document-codec-replay-and-projection-gate-laws/🔣️pair-progress.json (g1-m14, 13:35)

## Fetched from g1-m07, 23 December 17:31 (job turn verdict)

`🧵️job/🦀️.rs` arrived at 17:16 declaring `turn_refusal` without its folder. Taken unchanged:

- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧫️fixtures/🔣️.json`
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs (g1-m21, 22:50 version, held back here; 23:50)

## Fetched from g1-m15, 24 December (MCP build surface)

The owner published the surface that covers `stage quickcheck` and `fleet agents`; it had not arrived here. Taken unchanged; it replaces the `excluded` entry added for `stage quickcheck`:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets/🏗️build-surface.json`
