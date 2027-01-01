# BIM Section cleanup and outline selection checkpoint

## Follow-up source review

The 82-row source review in `🗑️generated/section-paid-retirement-followup-exact.json` has SHA-256 `9739f323fa8c408b12d0875620c9d5abef9458081d2d4ee6e512bef3f1589390`. It replays against the held source and staged parents with 38 layered replacements, 13 frozen replacements, 31 additions and zero preimage mismatches. It is separate from the sealed 76-row native validation selection.

- Successful Section outline publication leaves the remaining pick work attached to its original typed command. The command can publish the usable result while retaining ownership of the pick cleanup.
- The Section pick adapter quotes the numeric grid vectors and the enclosing frame transfers before it moves ownership. It admits the vectors in order and advances their controlled retirement through the original work context.
- Published outlines and cancelled, unpublished builders stay in their source slots while a transfer grant is denied. A successful transfer moves one outline at a time into the owner retirement slot. The command can finish handing off a cancelled builder through owner maintenance when an older outline occupies that slot.
- The owner quotes the next eligible transfer before maintenance or teardown. The quote covers a current published outline during teardown and a newly cancelled, unattached job. The unpublished handoff moves the builder and its destination slot without moving the full pick work. The [quote fixtures](bim-section-retirement-quote.cases.json) cover the shared grant.
- Rendering borrows the stored selection, skips group expansion when the selection or group set is empty, and marks selected entries of the 64-row outline page in a fixed-width mask.

## Verification

- Run `20261231T181712574Z-98213-5p6o9l` verified the exact ancestry.
- Run `20261231T181712563Z-98214-v5kwu1` passed five tests and 41 assertions across [the retirement-transfer fixtures](bim-section-retirement-transfer.cases.json) and [the selection-render checks](bim-outline-selection-render.test.ts). SQLite checked the transfer and selection contracts. Tree-sitter parsed the changed Rust postimages and the checks authenticated their hashes.
- Rust compilation and mounted execution of the follow-up are pending. Full accounting for the grid's native cell tree and nested vectors, published pick ownership, and the final request reference remains open. Selection paint has no measured mounted latency result yet.

## Release status

The native resolver and all three downstream watchers were alive at 18:17 UTC. The resolver advanced from lock 246 of 254 to 247 of 254 and was waiting for host admission at the framework lock. The 18:13 capacity sample reported three running grants, 18 waiting requests and the warden in danger. The [sealed validation selection](bim-outline-section-validation-selection-1231.md) is the watchers' input. The verified artifact, bilingual mounted acceptance and visual acceptance are pending. The Pages checkout still has release descriptor SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. No new build was installed.
