# Regional Tender Layout publication

The native Tender export command now offers editable Layout in Swiss German and Austrian German in all twelve Tendering, GAEB, ÖNORM and SIA editors. The locale is recorded in the document and used by native revision import for number parsing and the comparison of calculated fields. Existing English and German choices remain available. Money formatting groups integer cents without a floating-point conversion. Grouping edits are accepted only in the integer part of a complete number.

## Verification

- All 24 Tendering Rust model tests passed. The regional fixture checks the exact published Swiss and Austrian separators, round trips, accepted grouping variants and malformed numbers.
- The TypeScript implementation generated edited Layout files for all four locales and supplied expected Tendering revisions. The Rust suite recovered identical documents. The TypeScript Layout reader independently reopened Rust output for all four locales, plus the mixed-VAT and unpriced publications, and reapplied an editable quantity change.
- The paired component JSON and Pack round-tripped exactly. The Python registration verifier checks the export format order against Rust for all twelve editors. Its outdated check for an absent retained media action now verifies the current port, filename, media type and format.
- The packed-site browser smoke test now submits Swiss and Austrian Layout revisions, reloads the same document between revisions, and checks that a native Save retains the second grouped quantity. Node syntax checking passed. The smoke test still needs the actual packed site.
- The host integration tests and native command execution are pending. The live release build is waiting for project-graph memory and no integrated distribution has been staged in the Pages checkout. The shared Store closure still blocks native graph verification.

The [native Layout Open note](native-layout-open.md) records the current paged source harness, including a direct small-grant retirement stall. The [native PDF profile check](native-pdf-profiles.md) covers the PDF flow input for mixed VAT and unpriced invitations. PDF serialization still requires the actual writer build.
