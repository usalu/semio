# 📮️ Landing order: `product-code-declares-its-crates-stage`

Sum `fea37155df4a88a7419d4fcb279521cef4539fa074f83abc03c602e9bdc31cee`, 9 files. Nine crates declare the own crates their code already uses

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" product-code-declares-its-crates-stage --write
```

Dry run at 14:21:38: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | product-code-declares-its-crates-stage
- Read at 14:24:02, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📦️packages/🦀️rust/Cargo.toml`
2. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml`
3. changed `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️ingest/📦️packages/🦀️rust/Cargo.toml`
4. changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📨️runtime-mailbox/📦️packages/🦀️rust/Cargo.toml`
5. changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🛎️frame-actions/📦️packages/🦀️rust/Cargo.toml`
6. changed `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml`
7. changed `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml`
8. changed `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
9. changed `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/📦️packages/🦀️rust/Cargo.toml`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" product-code-declares-its-crates-back-stage --write --receivers-read="roll-back of product-code-declares-its-crates-stage"
```

It puts the 9 changed files back to live's text of 14:21:38; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What is broken on live (read):** nine crates name another of our crates in product code and do not declare it in their manifest. Rust refuses that. Found by `undeclared-crates.py` over all crates that mount a file changed today, and four of them in the night's compiles and readings.

| Crate | Missing line |
|---|---|
| semio-renderer-wgpu-frame-actions | semio-renderer-wgpu-engine-attach |
| semio-renderer-wgpu-runtime-mailbox | semio-framework-blob-folder |
| semio-s-artifact-procedural-3d-io | semio-s-artifact-stdio-dxf, semio-s-artifact-stdio-step |
| semio-s-artifact-stdio-xlsx-base | semio-s-artifact-stdio-xlsx-base-worksheet-source |
| semio-s-artifact-remodel-remodeling-cmd-ingest | semio-framework, semio-s-artifact-remodel-remodeling-write |
| sequence-v1, vcs-v1 | table model and value model of stdio semio |
| semio-s-artifact-puzzle-5d-puzzle5d | semio-s-plugin-puzzle-assembly |
| semio-s-spatial-kernel-semio-mesh-export | semio-framework-3d-brep-surface |

- **What it changes:** only added lines in nine manifests, no source file. For the first five I followed every path dependency: none leads back to the crate itself.
- **Why now and together:** nearly all locks refuse at the moment and are renewed after this. Every manifest line that comes later makes some of them refuse again.
- **Risk:** a crate that lacks a declaration cannot compile today, so a further line cannot break it. Whether it then compiles is open: other faults may hide behind it.
- **Not run:** any compile. Carried jobs wait for the hub's disk.
- **Left out:** 25 gaps in test code; they stop tests, not builds. List: `undeclared-crates-2026-12-31.md`.

## Tests to run on live afterwards

None named.
