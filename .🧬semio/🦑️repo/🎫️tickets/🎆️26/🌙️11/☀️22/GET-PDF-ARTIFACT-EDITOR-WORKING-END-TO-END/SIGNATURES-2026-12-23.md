# 🔏️ PDF digital signatures (2026-12-23)

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `T` = this ticket.

## State in one line

Stage 1 (verification and the Signatures panel) is written and stacks. **Nothing of it has been compiled or run.** Stage 2 (signing) is on disk, switched off and not wired.

## What was checked

| Check | Result |
| --- | --- |
| `rustc -Z parse-crate-root-only` on every new Rust file and every `.rs` file the patch touches | all parse |
| `stack-patches.py`: the 20 patches `land-batch.py` lists, then `signatures.patch` | 21 of 21 OK, no fuzz |
| Fixture generators (openssl, LibreSSL 3.3.6) | ran; 33 documents, 7 CMS signatures, 6 key files |
| Type check, unit tests, served app | **not run** |

One early scratch test run was queued and never compiled: it ended with a lock-file refusal (`EXIT 2`, `🗑️generated/cargo/sig-scratch.log`). None of it is queued any more.

## Test command (after the batch is landed and BUILD-HOLD is gone)

```sh
sh "$T/cargo-gate.sh" signature test --manifest-path "$PWD/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-signature
```

- 6 tests: digest answers, every openssl CMS signature verified and tampered, trust, every fixture document against its verdict, trust and details apart from integrity, stepped progress.
- `--features signing` adds 4 (RFC 6979 vectors, key files with `openssl cms -verify`, append-and-keep, refusals).
- The panel has no test of its own.
- The new workspace member changes `📖️pdf/Cargo.lock` by path packages only. If the build refuses the lock, run the update command it prints.

## In the tree (mounted by nothing until the patch lands)

- `B/🔨️modules/🔏️signature/`: crate `semio-s-artifact-stdio-pdf-signature` (manifest, `📋️project.json`), `🔎️verification` with `🔀️changes`, `🗂️file`, `✉️cms`, `📜️certificate`, `🔑️keys`, `🌿️der`, `🧮️numbers`, `#️⃣digests`, tests and fixtures with their generators. All keys are **test material**.
- Same folder, behind the off-by-default feature `signing`: `🖊️signing`, `🗝️pkcs12` with `📼️classic-ciphers`, the private-key parts of `🔑️keys` and `✉️cms`.
- `B/✏️editor/🖼️page/🔏️signatures/🦀️.rs`: the panel.
- `B/✏️editor/🖼️page/🔏️signatures/🖊️signing/🦀️.rs`: the unwired signing UI.

## In `SIGNATURES-PATCH/signatures.patch` (number 21)

PDF `Cargo.toml` member; panels `Cargo.toml` (two dependencies) and module mount; window layout and registration; editor and viewer render arms; viewer window definition; `original_custody::latest`. `land-batch.py` does not list it yet: add `"SIGNATURES-PATCH/signatures.patch"` at the end of `STEPS`.

## What stage 1 does

- Panel "Signatures / Signaturen", English and German, in editor and viewer: signer name from the certificate, claimed time, reason, location, algorithm, certification level, certificate chain facts.
- Integrity ("signed bytes unchanged / changed / could not be checked") and identity are separate statements. No trust list exists, so identity always reads "not verified". No text says "valid".
- Unsupported digest, algorithm or format reads "could not be checked". SHA-1 and RSA below 2048 bits are flagged weak.
- `/ByteRange`: four integers from 0, the gap exactly this object's `/Contents` hex string, the end at end of file or at `%%EOF`. CMS padding must be zeros.
- RSA PKCS#1 v1.5 and RSA-PSS, ECDSA P-256 and P-384, SHA-1 and SHA-2; `adbe.pkcs7.detached`, `ETSI.CAdES.detached`, `adbe.pkcs7.sha1`.
- Changes after signing: each added, changed or removed object gets a role (further signature, form entry, comment, validation data, metadata, content), judged against DocMDP. Anything without a role is content.
- Attack fixtures: incremental update without cross-reference, trailing bytes, replaced content, swapped page contents, filled dangling reference, new page tree, page disguised as a form, widget moved over content, wider and narrower gap, bad ranges, missing `/ByteRange`, redefined signature object. Their expected verdicts are **unproven** until the tests run.
- Cryptography is written here (the repo had none for public keys; SHA-256 and AES are reused). No external runtime library.

## Open in stage 1

- Compile errors are likely: type and borrow checking never ran.
- The panel verifies in one go while rendering: no progress or cancel, although `Verification` is stepped. Files over 64 MiB are not checked.
- Each render hashes the retained object graph, also for unsigned documents.
- Not checked: revocation (CRL, OCSP), timestamps, DSS content, name constraints and policies. FieldMDP field lists are not read (a form change under FieldMDP reads "could not be checked").
- Not detected: content prepared before signing (shadow "hide" inside the signed revision), and a signature removed by a later update.
- Encrypted files: integrity is checked, name, reason, location and field name are not shown.
- No independent PDF signature validator is installed (no pdfsig, no pyHanko). openssl checks the CMS layer only.

## Stage 2: what is missing

- Compile and run all of it (`--features signing`).
- Private-key arithmetic is designed to be constant-time: fixed-width Montgomery multiplication, 4-bit windows with full table scans, complete point addition, Fermat inversion, RFC 6979 nonces. There is **no blinding** (RSA has no base blinding and no CRT) and **nothing measures** that the compiled code stays constant-time, in particular on wasm. Review or add blinding before enabling.
- Wiring: the action, dialog, panel row, rosters and fault notices are not in any patch. An earlier draft of that wiring was replaced by the stage 1 patch; `🖊️signing/🦀️.rs` holds the UI functions.
- Password and key: wiping covers key limbs, the held password and derived keys, not every intermediate copy (decoded key file, payload string).
- From the native-save append crate: **nothing**. Signing writes its own revision and hands out a signed copy; `page-map` and `increment` need no interface change.

## Found by reading, for the owner of the save route

`signature::permits` (used by `💾️native-save/🧱️program.rs` for certified files) accepts any dictionary with `FT`, `Fields` or `Subtype /Widget` as a form object. A page restated with an `/FT` key passes at level 2, as does a widget moved over page content. The new `🔀️changes` analysis judges by role and could replace it. Not changed here.
