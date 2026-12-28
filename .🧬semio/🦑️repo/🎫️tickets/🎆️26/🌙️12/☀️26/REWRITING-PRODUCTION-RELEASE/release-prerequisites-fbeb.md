# Release prerequisites at fbeb cut

Read-only recheck of the same ten inferred prerequisites as `release-prerequisites-6fd7.md`. The retained `repo-2.receipt.json` identifies `sha256:fbeb31800160d3eb3b902d47c749a32673386d5fad327bc7c9df0a7137232c9f`, generation 1145, 211,566 files. The active graph plan remains authoritative. Products and task receipts were checked in the live store and owner paths; ignored task receipt directories were also checked in the retained tree. Presence and nonempty files are not proof of freshness or full integrity against this cut.

| Prerequisite | Current evidence |
| --- | --- |
| Rewriting session | Expected release session file absent; registry owner task receipt directory absent live and retained. |
| Plugin web support | Release shard and preview2 directories have owner manifests and all 16 listed nonempty files; live support receipt names prototype paths, retained receipt absent. |
| Infinite fonts | Release owner manifest and listed nonempty font file present; live and retained fonts task receipts absent. |
| Canvas runtime assets | Seven release owner manifests and their 11 listed nonempty files present; stage-runtime-assets task receipt absent live and retained. |
| Flow browser wasm | Expected release Flow directory and owner wasm receipt absent live and retained. |
| Surface wasm | Release package owner manifest and its six listed nonempty files present; live wasm task receipt names prototype, retained receipt absent. |
| Editor wasm | Expected release package absent; live wasm task receipt names prototype, retained receipt absent. |
| NodeGraph wasm | Release package owner manifest and its six listed nonempty files present; live wasm task receipt names prototype, retained receipt absent. |
| Trinity component model | Expected release component-model directory absent. No component task receipt was found at the previously identified owner; the authored Trinity composition project is now named `@semio-tech/trinity-plugin` and has no component target or receipt directory, so the precise inferred owner needs the active graph to confirm. |
| Assets build | All six outputs declared in the retained project exist in both retained and live trees; no build receipt at that owner in either. Contents and source freshness were not revalidated. |

Thus none of the ten has both a matching release-profile task receipt and product established by this check. This does not predict failure: the active full graph may schedule and publish the missing products and receipts. No fresh graph, compiler, mount or product/source modification was initiated.

The live planner has now named `semio-hub-trinity-component`. Its exact package is `🌎️hub/🧩️compositions/🔱️trinity/🧩️component/📦️packages/🦀️rust/Cargo.toml` and declares `trinity-rewriting` with `s.trinity.rewriting@1/*#editor` in both the live tree and the retained build tree (`20261228T044449729Z-24935-r2aioq`). Neither copy of the package directory contains a task receipt. This identifies the inferred component producer by the active plan and authored manifest.
