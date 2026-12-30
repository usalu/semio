# PDF signing, 2026-12-28

`P` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page`. Changeset: `STAGE-SIGNING/` (not landed, live tree untouched).

## The audit claim

Confirmed. `P/🔏️signatures/🖊️signing/🦀️.rs` is in no `mod` or `#[path]`; `signing_dialog` occurs only in that file. The panel `P/🔏️signatures/🦀️.rs` is mounted by `P/🗂️panels/🦀️.rs` and only verifies. The file could not compile as it stands: it calls helpers and fault variants the panel no longer has (see `signing-readiness.md`). The crate feature `signing` is enabled by no product crate.

## (a) Visual signature: staged

Before: freehand ink (one annotation per stroke), image insertion (page content) and free text existed. Missing: a grouped drawn signature and a typed one. Found while reading: moving, resizing or aligning an annotation changed `/Rect` only, leaving `/InkList`, `/QuadPoints`, `/Vertices`, `/L` and callouts at the old place.

| Change | File under `P` |
| --- | --- |
| `place_annotation` carries the geometry; used by move, resize, set-annotation and align/distribute | `🖱️object-edits/🦀️.rs`, `🔀️arrange/🦀️.rs` |
| `create-annotation` kind `signature`: strokes (`extra`) join the signature of the same pen within 36 units into one `/Ink`; without strokes a one-line Times-Italic `/FreeText` sized to its box; `/NM Signature<n>` | `📄️document-edits/✒️signature/🦀️.rs` (new), `📄️document-edits/🦀️.rs` |
| Armed pen `signature`, pen options, toolbar toggle and hint (en/de, says it is not a digital signature) | `🖐️manipulation/…`, `🔭️view/🦀️.rs`, `🧭️view-controls/…` |
| Inspector input "Type signature (not a digital signature)" / "Unterschrift tippen (keine digitale Signatur)" | `🔎️inspector/🦀️.rs`, `🪟️windows/🦀️.rs` |
| `markup_form`, `fresh_font` made `pub` | `✍️authoring`, `🧮️content-ops` |
| Fixture, pypdf oracle, Rust tests, one view-controls label | `🧪️tests/🔬️unit/✒️visual-signature/`, `🧪️visual-signature.json`, `🧪️view-controls.json` |

An image signature is the existing "Insert image" (local file import; movable and resizable); nothing was duplicated.

### Evidence

- pypdf (test-only, throwaway venv) reproduced all 5 reshape expectations with `pypdf.Transformation`, and round-tripped the 3 drawn-signature `/InkList` expectations: `ok 5 reshape 3 drawn`.
- Every staged `.rs` file parses (`rustc -Z parse-crate-root-only`). The JSON fixtures load.

### Unverified

- No type check, no Rust test run (no cargo slot). No rustfmt on this host.
- No browser run: toolbar, inspector input, pen gesture, how Times-Italic text looks on the canvas and in other readers.
- The pypdf oracle checks the fixture's expected values, not bytes written by our encoder.
- Known limits: a resize scales ink line width and typed text with the box (standard appearance mapping, §12.5.5); after a file is reopened a further typed signature may add a second Times-Italic font resource; undo of a joined stroke removes that stroke only (by the mutation inverses, untested).

### To run when the slot is free

`repo stage cargo <ticket>/STAGE-SIGNING -- test` for the page crate that holds `🧪️tests/🔬️unit` (filters `visual_signature`, `page_tools`, `view_control`, `manipulation`), then `repo land <ticket>/STAGE-SIGNING`. Python: `python -I …/✒️visual-signature/🐍️.py` with pypdf installed.

## (b) Digital signing with a certificate: not mounted

It cannot be delivered soundly now. Nothing was wired, and the signing sources are unchanged.

What exists (read, not run): `🔨️modules/🔏️signature/🖊️signing` appends a signature revision (`adbe.pkcs7.detached`, SHA-256, classic or stream cross-reference, DocMDP) and verifies its own output; `🗝️pkcs12` opens key files; `🔐️signing-custody` is a tested state machine (ticket harness only) with no caller.

Missing, all required before a Sign action may appear:

1. **Proof of validity.** The `signing` feature has never been compiled. No output has been checked by openssl or pyHanko. Needed: `cargo test --features signing` on the signature crate, `openssl cms -verify` on the extracted container, pyHanko validation (integrity, coverage) for classic-xref and xref-stream inputs, an already signed input and a tampered output.
2. **Private-key side channels.** No RSA base blinding, no CRT fault check beyond the self-verify, constant time claimed in source and never measured (also not for wasm).
3. **Key file custody.** The password has a route (`ActionArgDef::secret` plus handle swap at command ingress, as `protect-document` does). The key file has none: `Effect::RequestFileOpen` returns a data URL inside ordinary action arguments, and there is no secret flag on it. Needed in the framework: a secret file pick that hands the bytes to local custody and puts only an opaque handle into the action, proven by a registered-app test that searches history, effects, snapshots and diagnostics for witnesses (also for agent/MCP invocation).
4. **Bounded work.** `pkcs12::open` (up to 2,000,000 KDF rounds), RSA signing and the built-in re-verification are synchronous, without progress or cancel. Needed: resumable stepping or a measured admission bound, run as a cancellable job.
5. **Editor integration.** Action and bilingual dialog, roster and dispatch entries, fault variants (`SignPassword`, `SignEncrypted`, `SignLocked`, `SignCertifyLate`, `SignFailed`), source = retained original at a bound revision (refuse on change), download of the signed copy, and an end-to-end browser test in en and de.
6. **Wiping.** Intermediate copies of password, payload and decoded key file are not wiped.

The text of the unmounted dialog ("stays on this device, is not part of the history") is a promise that item 3 does not yet keep.
