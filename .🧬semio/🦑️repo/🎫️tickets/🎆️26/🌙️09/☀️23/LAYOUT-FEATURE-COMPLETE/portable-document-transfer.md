# Portable document transfer owners

The ShellHost transfer scope imported two absent modules. The canonical portable archive already exists under OS spr channel archive portable, with SEMIOAP1 schema and closure validation; the byte-file tree and browser blob store also exist. The scope now uses a byte-file bridge over those existing owners. Export verifies the authorized byte tree and writes the canonical archive format; import opens its canonical document first, asks its loaded guest for references, then authenticates and pins only that content closure before publishing. Failed staging releases its temporary holder.

The new language-neutral fixture checks canonical bytes against a separately assembled Node Buffer oracle and exercises invalid rosters and truncated-content rollback. Run 20261226T204604531Z-77762-dmm3me passed one test and 12 assertions. The retained transfer and retry suite passed eight tests in 20261226T204709100Z-80789-humsvb using a scoped Vitest root and ticket-local config; repo test-file did not register the original test file. No Vite build was run.

Limitation: a source scan found the generic plugin dispatcher for archive-byte-references-v1 but no implementing production app. Apps declaring byte files require this query to export or import their referenced content; the bridge refuses when the guest does not provide it.

## Live renderer dependency repair

The direct React dependency scan at 22:19 found seven unresolved imports and exports. The reviewed 21:06 file cut confirmed the document-query and holder contracts, while the live callers expected three newly separated owners. The browser codec adapter, the ShellHost reference inspector, and the ShellHost export adapter now provide those owners. They use the live paged portable codec and the existing content tree and blob cache. A concurrent replica update supplied the two byte-file bridge exports before the write reached that file, so the repair preserved those exports.

The new regression uses the existing JSON attachment fixture, compares the full staged file against an independent Node Buffer assembly, and verifies that the IndexedDB holder is released after trailing content is refused. It failed first on the missing browser adapter. All 11 byte-file tests then passed with 57 assertions in run `20261226T222300522Z-3898-x5lwfu`. The eight ShellHost retry, transfer and publication tests passed in run `20261226T222234796Z-2746-sjcxlc`. This work did not start a release build.

An independent TypeScript import and export scan of the React entry, transfer scope, and backbone document events passed all 826 visited modules in run `20261226T222452303Z-11309-b9goou`. The scan also exposed a type import in the linked-artifact source. That import now reads `LocalDocument` from its existing config mutations owner.

## Release-session recovery download linkage

The final Vite preflight found that the live backbone worker still imported the reference inspector and portable export from the byte-files implementation. The recovery download now uses the same inspector and export owners as the regular document transfer, including the export owner’s media type. The standalone canonical distribution linker passed all 2,016 modules against the staged Layout release session in run `20261226T225607001Z-50725-kouimp`. The two focused transfer suites passed all 19 tests. The release build remains with its existing owner.
