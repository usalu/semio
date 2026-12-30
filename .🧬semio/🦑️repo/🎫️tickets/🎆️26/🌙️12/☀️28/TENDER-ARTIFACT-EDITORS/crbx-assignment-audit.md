# CRBX assignment audit

Read-only source audit of browser and native CRBX import, export, and revision. No executable reproduction was run.

## Findings

1. **Native revision invalidates Semio graphic assignments.** `🗿️artifacts/sia/📦️crbx.rs:217` regenerates the E1S and native companion, then copies every other original ZIP member unchanged (`:235–236`, `:290–303`). This includes `semio/position-attachments.json`, whose `e1s` field is the SHA-256 of the original E1S. A revision changing E1S bytes therefore retains a stale digest. Native reopening checks only the tender (`:238`), so it returns success, while browser attachment listing rejects the stale digest (`formats/sia-position-attachments.ts:64–69`). Native structural edits can also invalidate the stored ID/code pairs. Revisions should verify the manifest and linked bytes, validate every assignment against the revised document, and rebind the digest, or explicitly refuse unsupported edits.

2. **Native import silently loses native-only data after external amount edits.** Browser `formats/sia-archive.ts:23–48` reconciles isolated external G6 quantity/price changes into the native companion while retaining stable item IDs and other native fields. Native `🗿️artifacts/sia/📦️crbx.rs:198–212` accepts only byte-exact replay and otherwise returns the E1S projection, retaining commercial warnings but emitting no companion mismatch warning. Thus an externally priced Semio CRBX accepted by the browser loses native fields and identifiers on native import; fresh native export cannot reconstruct them. Align reconciliation or explicitly report/refuse this loss.

3. **Both normal tender readers ignore the assignment manifest.** Browser `formats/sia-archive.ts:53–61` and native `🗿️artifacts/sia/📦️crbx.rs:147–148` return a tender without checking or carrying graphic assignments. The browser only verifies assignments when listing attachments (`formats/sia-attachments.ts:96–102`), and native has no corresponding manifest handling. A damaged or stale manifest can therefore be imported as a normal tender and a fresh export contains no assigned files unless they are separately selected again. `🧪️tests/sia-position-files.test.ts:60–64` explicitly demonstrates that browser tender import accepts changed wire or linked file bytes while attachment listing rejects them. Import/export UI should make this separation and any loss visible, and native must not silently treat an invalid assignment as preserved.

## Existing safeguards

Browser `preserveSia` validates link bytes and the original E1S before supported changed revisions, checks stable item IDs and codes, and rewrites the manifest for the revised E1S. Browser repacking deliberately removes a link when replacing its file without a new position, avoiding silent reassignment. Browser attachment matching requires explicit selection and checks unique destination codes.
