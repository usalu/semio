# Fleet snapshot and kernel peer audit

Read-only inspection, 2026-12-30. No build, copy or source mutation. Authenticated `repo fleet mesh call <origin> read` of the following three kernel files on `g1-m17`, `g1-m21` and `g1-m22` returned the same SHA-256 values as local:

| File under `🧰️framework/🔨️modules/🎠️kernel` | SHA-256 |
| --- | --- |
| `🦀️.rs` | `8d15651c7c4bf10611d2822048cc27c3f3030e566455b6d3256ff252e6c203d8` |
| `📋️clipboard/🦀️.rs` | `49773c3575567d675b88e9f91efbbe5e5b96d74f864c82e53e4b03f38ba00552` |
| `📤️return/🔤️json/🎠️kernel/🦀️.rs` | `3e2c8df66365e9203af86c5d031c900b4e9636d1a37afddc2a43fb3690e5ac06` |

Decoded m17 contents of these three files contain neither `ClipboardSource` nor `ClipboardWriteFromOperation`. The three peer hashes match local, so no differing authored kernel authority was found in this bounded sample. This is not a survey of every downstream source. The separate authenticated caller comparison and failure provenance are in `clipboard-source-cut.md`.

The remotely allowed generic `run` supports a task, `--configuration`, `--source=snapshot` and a `--snapshot=sha256:<digest>` token in the operation catalogue (`🏗️build/⚙️operations/🔣️catalog.json`, `run`). This is not requester-source transport. `👷️worker/🟦️.ts:76–79,119–136` waits for the replica cut and launches the resolved command in its own checkout. Explicit pin reuse reads the worker-local per-task-and-roots `.reuse` record, takes its lane, and checks its recorded receipt and sealed manifest (`📸️snapshot/🔁️reuse/🟦️.ts:17–20,36–55`). A missing, different, busy or moved explicit pin refuses (`📸️snapshot/🟦️.ts:700–704`); it does not fetch the requester’s local cut. Omitting the pin captures the worker’s own current source. Thus neither form guarantees carrying the exact local snapshot to m17. `retainedSource` remains limited to the separate Process matrix operation; `nativeSource` is restricted to the signed native `test-file` route (`remote-operation/👷️worker/🟦️.ts:58–61`).

The known family target is `@semio-tech/stdio-gltf-rs:test` from `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📦️packages/🦀️rust/📋️project.json`. Its package router calls `runArtifactRustPackageMain` with all workspace family packages; it is broader than the focused editor unit test. No `📋️project.json` was found under the editor package itself. The generic hypothetical CLI shape is `repo fleet run run --on=g1-m17 -- --configuration=release --source=snapshot --snapshot=sha256:<digest> @semio-tech/stdio-gltf-rs:test`, subject to catalogue argument parsing and a matching pre-existing worker-local record; this audit did not execute it or prove worker readiness. It cannot solve the missing exact source transport by itself.
