# Puzzle5D 5D catalog consumer

The existing retained import job already decodes the exact `block5d.catalog.geometry.v2` JSON and `block5d.catalog.geometry.bundle.v1` bundle into the bounded geometry catalog, including authored 2D and 3D presentation, grips, representations and Block source compatibility. Its advertised `kit:in` kind was `kit.catalog`, so the separately typed Block 5D output could not be connected by kind.

Puzzle5D now advertises `catalog5d:in` as `kit.catalog.5d` with Kit × Type media and routes it through the same retained geometry import. The 5D input accepts the exact structured geometry schema and the existing intrinsic bundle path; other schemas are refused before the 3D kit fallback. Existing `kit:in` remains available for the 3D catalog and its previously supported geometry path. The Block producer owns registration of the shared 5D kind descriptor.

A neutral port/schema fixture drives a Rust contract test, and a mounted retained-import test covers exact geometry and foreign schema refusal. Existing exact import tests cover representation, signed-zero, source compatibility and atomic conflict behavior. Independent Ajv validation and an independently expressed fixture acceptance oracle passed in repo run `20270101T113601321Z-82270-rkzn98`; source-routing assertions passed in run `20270101T113610643Z-82585-c0g3fj`. These are fixture and source checks, not Rust execution. The tests were authored before the implementation, but no Rust red or green run was started because the active native/release build owns the available build capacity. The mounted new port and ZIP route therefore still require native compilation and execution, and an end-to-end typed Block-to-Puzzle connection remains to be verified.

## Intrinsic ZIP follow-up

The new mounted retained-route regression sends `DslValue::Bytes` with the actual intrinsic bundle schema to `catalog5d:in`. It checks wrong asset ownership fails without publication, compares the resulting embedded GLB bytes to the existing fixture’s original bytes, checks compatibility, and asserts that structured admission remains false for the ZIP schema. This Rust test has not been compiled or run.

Host workflow negotiation (`🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/🦀️.rs`, `negotiate_wire_format`) chooses a single intrinsic schema from the shared kind descriptor; the 5D descriptor currently declares geometry v2, not the bundle schema. The original media custody manifest (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`, `prepare_media_payload`) receives intrinsic values without structured-admission approval and donates their retained payload. The ordinary reserved snapshot import dispatch recognizes the bundle schema and admits its byte value. Archive producer dispatch is natural-file-only, so this direct intrinsic ZIP test does not establish that a normal negotiated Block-to-Puzzle edge chooses or produces the ZIP schema. A host-level negotiated round trip remains necessary.

## Typed bundle input

The producer is introducing the separately negotiated `kit.catalog.5d.bundle` kind and `catalog-bundle:out` with bundle schema. Puzzle now declares `catalog-bundle:in` of that kind. Its retained import accepts only intrinsic `block5d.catalog.geometry.bundle.v1` on this port, checks media type and routes the owned byte value through the existing bundle decoder. Structured admission remains false. The neutral fixture checks port/kind and structured schema refusal; a mounted retained-route regression checks exact original GLB bytes and foreign intrinsic schema refusal. Ajv validation and the independent structured admission oracle passed in run `20270101T114040645Z-87814-ayddpf`. Rust tests and a full host-negotiated cross-plugin round trip remain unrun. The receiving code proves direct retained admission only; it does not prove producer publication, scheduler custody or end-to-end availability.

## Intrinsic port binding after the bundle descriptor

The reserved receiver now requires the exact typed port for each 5D profile:
the new JSON port accepts geometry text and the new bundle port accepts
intrinsic ZIP bytes. The existing kit input keeps its established routes.
The retained-import regression drives actual ZIP bytes through the bundle
port, verifies the exact decoded GLB and directional compatibility, and checks
that wrong port, wrong schema and wrong attachment owner fail without changing
the snapshot. This supersedes the earlier exploratory test that imported ZIP on
the JSON port. Managed syntax run 20270101T114227510Z-89663-ddu5ch parsed both
editors, the Puzzle entrypoint and the corresponding port tests. Full Rust
execution and the mounted, host-negotiated edge are still pending. The
synchronous Block bundle output can supply inline meshes. Stored references
still require the authorized range-based exporter; the browser file exchange
already uses its separate retained export plan.

## Retained stored bundle boundary

A typed MediaOut goes through MembersCtx::export_media. An operation is
resumable only when Block registers an export-media factory for that exact
port. The existing typed command path captures DocumentOriginalReadAdmission
from its mounted instance, document, revision, generation and work coordinates,
then donates the authority to ArtifactOwnedToolJobContext under a paid effect.
The media preparation keeps a SnapshotRead for the selected snapshot, which
does not authorize stored byte reads. A retained bundle request would need
the document capability and wake bound to the exact media operation, with
retirement through MediaExportPreparation and ArtifactMediaExportRequestRetirement.
It cannot borrow a typed command's authority.

Current ArtifactMediaExportResult::into_batch_media assembles pages into a new
contiguous vector and assumes UTF-8. A native bundle receiver requires a
funded, incremental transfer and cancellation retirement before publishing
the intrinsic bytes, or a segmented intrinsic transport. The WGPU original
range path also still needs mounted positive fulfillment. No change was made
to let an unfunded byte owner or an unrelated operation supply archive data.

