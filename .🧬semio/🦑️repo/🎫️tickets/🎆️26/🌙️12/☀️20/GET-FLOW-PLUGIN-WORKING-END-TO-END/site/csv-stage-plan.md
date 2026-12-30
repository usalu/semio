# CSV–TXT staged boundary: read-only plan

No stage, overlay, lock regeneration, Cargo invocation, or product mutation has been started. See the later patch-only reconsideration for the clarified ticket-input boundary and remaining owner gap.

`repo land checkout` records preimage hashes and copies each selected live file into `<stage>/tree/<repository-relative-path>` plus a content-addressed `<stage>/base/<sha>`; see `🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts:159-175`. It is a Repo changeset, not a Git worktree. A separate Repo-managed live+stage scratch overlay is placed by `🏠️overlay-base/🟦️.ts:5-7` under the checkout short base, normally `~/.l/<four-hex>` on the checkout device. This is an overlay placement convention, not a declared mandatory location for the *stage directory*. `repo stage cargo` overlays and invokes the ordinary resource-controlled repo Cargo ingress (`🎭️stage-run/🦀️cargo/🟦️.ts:23-54,128-160`), and `repo land check` checks without applying.

**Constraint:** the user requires temporary files inside the ticket and forbids copying source into that ticket; normal `land checkout` necessarily copies source into its stage. A short stage outside the ticket avoids source-in-ticket and path length, but violates the temporary-file location rule. A stage in the ticket violates the source-copy rule (and increases path lengths). No standard checkout+lock stage route has been shown to satisfy both. Do not start the illustrative commands below without an explicit resolution of this conflict. Patch stages are a separate existing format that supports `stage cargo` with pinned inputs and a short owned overlay (`🎭️stage-run/🟦️.ts:268-277`); the lock owner `🎭️stage-run/🔒️lock/🟦️.ts:56-62,91-95` reads a standard `stage.json` and stages lock files, so this trace does not establish a patch-stage-plus-`stage lock` solution.

For the nine identified captured files (CSV workspace manifest, six package manifests, and two Rust leaves), base source content totals **29,542 bytes**; the stage tree and distinct base blobs normally require up to twice that before metadata, locks and overlay (deduplication and live drift can change it). With illustrative stage `/Users/ueli/.l/3f08/t`, the deepest two staged paths are 170 and 172 Unicode code points and 252 and 254 UTF-8 bytes respectively; that is before temporary suffixes or additional lock paths. Repo policy checks relative path characters, while filesystem and tool constraints may use different measures. Recompute lengths and check collisions for the actual resolved stage and every selected/derived lock before using it. Never assume a stage under the ticket satisfies the user’s 256-character restriction.

Subject to resolving the stated location conflict and after the current compiler has finished, the following is the concrete CLI form. These are instructions only; `C` is a repository-relative CSV root, `S` an approved unused changeset directory, and `R` the installed repo binary. Shell variables are shown to retain the exact variation selectors.

```sh
R=/Users/ueli/.local/share/semio/repo/g/d9aaa87b8019955071c64658f8157704da198a26647ae07c1327bf03431d1ee4/repo
S=<approved-unused-short-stage-directory>
C=✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv
A=🏅️standards/🔖️rfc4180/🪆️subsets/✳️any
"$R" land checkout "$S" "$C/Cargo.toml" "$C/📦️packages/🦀️rust/Cargo.toml" "$C/$A/✏️editor/📦️packages/🦀️rust/Cargo.toml" "$C/$A/✏️editor/👥️presence/🧬️schema/📦️packages/🦀️rust/Cargo.toml" "$C/$A/🧬️schema/📦️packages/🦀️rust/Cargo.toml" "$C/$A/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml" "$C/$A/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml" "$C/$A/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs" "$C/$A/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"
# Make the reviewed edits under $S/tree; add the actual neutral bridge test to the stage.
"$R" stage lock "$S"
"$R" stage cargo "$S" --configuration=prototype -- check --manifest-path "$C/Cargo.toml" -p semio-s-artifact-stdio-csv-mutations
"$R" stage test "$S"
"$R" land check "$S"
```

The desired logical edits, conditional on verifying the live preimages and tests, are exact: replace each leaf import `use semio_s_artifact_stdio_txt::TxtSnapshot;` with `use semio_s_artifact_stdio_txt_schema::TxtSnapshot;`; in the mutations package replace `semio-s-artifact-stdio-txt = { workspace = true }` with `semio-s-artifact-stdio-txt-schema = { workspace = true }`; remove the other five full-facade dependency declarations only after verifying their complete closures. The CSV workspace declaration can replace `[workspace.dependencies.semio-s-artifact-stdio-txt]` and its path with `[workspace.dependencies.semio-s-artifact-stdio-txt-schema]` and `path = "../🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust"`. Actual staged bytes and all other dependents must be reviewed against the live tree; do not rely on captured hashes as present-day facts.

`repo stage lock <stage>` offline resolves the affected workspace path-dependency closure and stages changed locks only after checking each (`🎭️stage-run/🔒️lock/🟦️.ts:54-95`); omit `--stale` to avoid unrelated work. Its resolved workspace set and output bytes are not known in advance. Do not manually edit them. A meaningful land check requires the actual bridge test and native/WASI dependency evidence, not just the ticket’s third-party fixture test. `land check` does not apply; any later application is governed by the coordinating owner and the existing shared-workflow authorization.

## Patch-only reconsideration, 22:26 UTC

The requested separation changes the earlier location analysis: an authored patch descriptor and diff may live in the ticket, while the repository owns its short, temporary overlay outside the source-tree ticket. This avoids `land checkout` and a second worktree for an isolated **Cargo check**, subject to the actual stage path limit and the existing owner’s custody. It does not by itself provide the complete staged changeset.

`🎭️stage-run/🩹️patch/🧬️schema/🔣️.json` defines `patch-stage.json` with version, lane, patch filename and digest, and exact file pre/post SHA-256 values; optional unchanged inputs carry individual SHA-256 values. `readPatchStageV1` accepts strictly relative, existing regular `✏️s/` source paths, parses matching unified diff sections, verifies preimages, postimages, bounded content and optional pinned inputs, and refuses symlink traversal. The selected CSV manifests and existing leaves are in that source root; new or deleted source files are not admitted by this patch reader. These are authored diff inputs, not copied complete source files. A separate new neutral test therefore also requires an owner contract beyond this patch format unless it is an edit to an existing admitted file.

For a valid prepared descriptor, the supported shape is:

```text
repo stage cargo <ticket-patch-directory> --configuration=prototype -- check --manifest-path <CSV-relative-Cargo.toml> -p semio-s-artifact-stdio-csv-mutations
```

The existing Cargo ingress chooses `withPatchOverlayV1`, verifies the patch and pinned inputs, uses the Repo-owned short overlay and verifies the live door; that owned overlay is removed after **each** command, including failure (`🎭️stage-run/🟦️.ts:268–295`, `🎭️stage-run/🦀️cargo/🟦️.ts:141–161`). A Cargo update via this ingress can perform a one-command offline resolution in that throwaway overlay, but does not publish or return lock-file bytes as a durable reviewed changeset; a later command starts a new overlay, not the updated one. `check` without `--locked` may itself resolve in the transient overlay, so success alone is not proof that the final locks were preserved.

The missing contract is explicit. `stage lock` first calls standard `landChangesetV1`, requiring `stage.json`, before it enters the overlay; after its offline `update --workspace --offline` and lock checks it calls `landCheckoutV1` to capture each live lock base and writes the changed lock under the standard stage tree (`🎭️stage-run/🔒️lock/🟦️.ts:54–102`). The patch Cargo entry expressly rejects a directory containing both `patch-stage.json` and `stage.json`. Standard `stage test` and `land check` likewise use the standard land changeset; no patch-stage lock extraction, closure verification and durable atomic publication interface was found. Consequently no existing complete patch-only manifest, lock regeneration, full gate and landing sequence meets the requested boundary. A durable owner would have to provide verified lock outputs and their exact live bases without copying original files into the ticket, plus the equivalent final gate/landing contract. This finding does not authorize bypassing the present owners, hand-editing locks, or copying out ephemeral overlay state.

Source reads `20261229T222616878Z-35107-yb7qjl`, `20261229T222622772Z-35987-yh7aph`, `20261229T222633822Z-37551-jcjexs`, and `20261229T222641032Z-38558-abzlme`. No stage, source copy, overlay, lock regeneration, compiler or source mutation was started.
