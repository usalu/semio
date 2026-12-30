# Named marked content in PDF accessibility review

The image review now resolves a named BDC property list using the normalized property ID in the snapshot. Import already binds the original resource names per page and rewrites BDC and DP names to those IDs. Inline and named property lists share the same MCID lookup. Missing, ambiguous, negative and noninteger IDs do not cover an image. An Artifact tag still suppresses the warning. Figure coverage stays scoped to the page and its MCID. [PDF 32000-1, §14.6–14.7](https://opensource.adobe.com/dc-acrobat-sdk-docs/standards/pdfstandards/pdf/PDF32000_2008.pdf#page=561)

The review probes the requested image operators in order using one cursor over each page program, and builds the covered page/MCID set once per review. A page with no image positions skips the marked-content scan.

- The original code failed the named figure case in `113118167Z-22620-ewcqdk`, interpreting its image as unmarked. In `113252620Z-40799-i7i4bq`, the mounted resolver matched six language-neutral fixtures with independent SQLite lookup. The focused panel witness covered one page using a named MCID and left a separate page with the same MCID uncovered. It also checked the actual scan examined 19,996 operators once for 4,000 image positions.
- [Named figure fixture](NAMED-FIGURE-FIXTURE-1130.md) contains the natural two-reader witness and a candidate-bound browser draft. The complete app/browser path and any form-specific cases are pending. This change does not certify PDF/UA.
