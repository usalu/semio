# Draw snapshot investigation

The browser-site release supports `--component-source=<full digest>`. The
component-source selector verifies the retained managed snapshot and the frozen
release lane holds it during component compilation. This is a component-source
guarantee, not proof that all browser-site inputs come from the same snapshot:
the release runner also invokes browser tools and distribution producers against
the live workspace.

The retained cut at `/Users/ueli/.l/3f08/c/06c26abec38a` has digest
`06c26abec38a709d13aacd0fc45fe3c6e085f13b047adc42554d0382330cfe5f`.
It predates live changes in the shared plugin/store publication API and must
not be published without a complete dependency-closure freshness comparison.
The scene-paint directory in that snapshot matched the live directory when
checked, but that is not a complete dependency comparison.

An admitted `repo cargo` invocation naming the retained scene-paint manifest
was attempted to investigate whether the regression can use the same source
cut. It has not reached Cargo: the capacity gate is waiting for a 2,112 MB
grant. Passing the manifest path alone has not been shown to issue the frozen
lane authority, so a successful compile would still need provenance evidence
before claiming that all inputs came from this cut.

Relevant owners:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🏗️run/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📸️component-source/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🎯️source-selection/🟦️.ts`

The last owner implements a verified closed source projection for its own MCP
release selection; this investigation did not establish an equivalent exposed
comparison for the entire browser-site output. `repo inputs` describes the
selected task's hashed inputs, but its existence alone does not establish a
complete cross-snapshot browser-site provenance proof.

An attempt to report the capacity blocker through repo MCP failed with
`blocker.store: corrupt event log: g1-server staged append size`. The shared
event log was not modified manually.

A subsequent current-source regression retry obtained a capacity grant but
failed before the test in `semio-os-history-record-decode`: the compiled
`StoredReference` lacked `is_canonical_line`, `HistoryOpMeta` lacked
`references`, and one caller omitted the new `sidecar` argument to
`RetainedHistoryOpMetaDecode::admit`. This is a separate shared history API
mismatch, not evidence about the scene-paint regression. The run did not
establish a snapshot-consistent regression or release.

The current mismatch is part of an unfinished per-operation reference-sidecar
wire-format change. Its new decoder and fixtures require additions to the
history schema, reference validation, and edit encoding/decoding. The
corresponding tracked work spans at least 13 files; it must not be reduced to
placeholder fields or rolled back just to make Draw compile. `repo claim who`
reported no matching owner but also thousands of pending replica events, so the
owner result may be stale. The retained cut predates that partial change and
contains the earlier matching decoder signature. A test naming that cut's
manifest was queued through `repo cargo`; its source provenance still requires
verification, and it cannot make the outdated cut publishable.

The delivered fleet mailbox warns that newer shared edits were restored after
this machine sent several files without base versions. In particular,
`🧑‍💻dev/🌐️site/📜️script.ts` is being restored with
`expectedDestinationReceipt`; its `previousManifestSha256` schema field does
not yet have corresponding publication logic. Preserve and reread the live
version before editing it. The installed `repo fleet agents inbox` command is
unavailable, so the delivered local mailbox was read directly.

At the latest check the reference-sidecar mismatch remained: the only
`StoredReference::is_canonical_line` definition or use outside the decoder was
a test invocation, and the edit decoder still used the older metadata admission
signature. Local capacity reported 319 MB spare, below the regression's
2,112 MB reservation. No gate was bypassed, and no release was published.

The supported fleet `test-file` operation also refused the Draw regression:
the hub held it back from all workers pending hub store writes and a trial
job. A new blocker report failed on the same corrupt `g1-server` event log.
The installed `repo test-file` does not route Node's `node:test` files; the
existing first-visit retry regression was instead run with
`repo tools exec node -- --test` and all five cases passed. Its current boot
source reloads after 404, 410 or a digest mismatch instead of retrying an old
manifest; transient failures retry without reloading.

The local `repo test-file` route reports a captured, pinned source snapshot and
checks the files used for subsequent live changes. A Node-test routing probe
demonstrated this provenance reporting even though the particular Node test
was not recognized by that route. This is stronger evidence than passing a
retained Cargo manifest directly, but it does not by itself prove that a
browser-site release uses the same complete dependency closure.

The Draw regression was subsequently admitted through `repo test-file`. It
did not run: `semio-os-history-record-decode` still failed on the three
reference-sidecar mismatches above. The tool reported 421 used files unchanged
against live, but warned that snapshot `dce750215fc6` may mix two moments, so
this attempt does not establish an internally consistent cut. Its result was
`INCOMPLETE`, with one test not run.

The fleet agent directory did not identify a history-sidecar owner. A
coordination request was sent to `g1-server/default` as message
`98b66b2a22d7c6a8`; the partially integrated changes were left intact.

On the next recheck the three previously missing history API pieces were
present in live source. Both a new browser-site build and the Draw scene test
still failed during compilation because the captured history Deflate source
referenced `✏️edit-prefix/🦀️.rs`, which was absent from their source input.
That file now exists in the live checkout as an untracked file. The test
reported 421 used files unchanged against live, but that result does not
establish that a missing module is still absent. Fleet blocker `g1-m10-1114`
records the capture/provenance issue. No output was published.

A second test capture, `2e04c523977c`, got past the missing history module
but failed compiling `semio-plugin-decl-media-ingress`: the captured kernel
lacked `OriginalMediaWirePreview`. That type and its kernel export are now
present in live source. The tool warned this cut may mix two moments, and no
Draw test ran.

A subsequent release retry captured component source
`41e1e74a1dfe982ec83eac9005476e874bee1869503e4b3ba50ebcad9f8fdfd1`.
Before it finished, a read-only comparison showed that the captured Draw
directory still matched live, but its shared history dependency differed in
five files. The stale build was stopped without publication. At that point the
machine was also near its disk hard floor and the build was waiting for a
Cargo capacity increase. Another cut and full closure freshness check are
needed; matching the Draw directory alone is insufficient.

The kernel's `OriginalMediaWirePreview` existed but was omitted from the
framework facade. Adding the re-export let consistent test snapshot
`aaeee567a24d` compile past that error. The same run failed in window scene
assembly because `TreeNode` does not implement `Clone`. The caller now measures
the existing carrier by reference, and snapshot `89d927161821` compiled past
that error. It then failed because the default mounted-snapshot preparation
returned `Fault` where `OriginalTurnFailure` was expected. The existing
`From<Fault>` conversion retains progress; the caller now uses it, pending the
next regression. The Draw test has still not run, and these compiler results
do not establish release readiness or full source-closure freshness.

Snapshot `59c969e84ae6` compiled the app trait conversion and found the same
error in the editor trait. That caller and its public test fixture now use the
same conversion. Snapshot `00c0a1982a46` compiled past both but failed in
document-backbone detach: `ActorBackboneChannelOwner::queues_empty` is called
twice and does not exist. Its existing `begin_retire` clears the queues, so a
separate check and retirement could lose messages if a producer races between
them. Fleet blocker `g1-m10-1119` requests a correctly synchronized drain and
retirement protocol. No Draw regression ran, and Pages remains untouched.
