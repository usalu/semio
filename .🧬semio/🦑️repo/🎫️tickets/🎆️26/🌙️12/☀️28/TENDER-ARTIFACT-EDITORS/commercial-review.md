# Commercial review

From Import, choose the review file input for GAEB, ÖNORM or SIA. The same view opens from the import preview, a rejected file or a retained original in History. On a narrow screen, History is in Settings. Search by position number, title, source key, visible label or value, then filter by scope and value type. Each page contains up to 30 fields. The Excel action exports the whole report regardless of filtering. Original file downloads the actual input bytes. Closing the dialog cancels active work.

The separate inspection worker reads the source directly. The editable bill, bid comparison, accepted prices and event history stay unchanged. Mixed rates and restricted discounts can be inspected without introducing a fake zero tax or price into a comparison. The view does not calculate the legal amount due. Unsupported files and ambiguous items may still be rejected. The field list covers the documented mappings. XML text values are decoded and trimmed. SIA numeric fields are converted to signed decimal strings. The original is the authority for exact wire content.

See [GAEB and ÖNORM](source-xml.md), [SIA](source-sia.md) and [Excel](source-workbook.md) for mappings and independent checks.

## Reproduction and evidence

Run the plugin test suite for search, report schema, source extraction, workbook and browser coverage. The browser case opens a mixed-rate X84, filters VAT allocations, checks accessibility, compares the downloaded original byte for byte and confirms that a filtered export still includes the discount. It opens ONLV from Import, finds the stated gross amount and checks that the original editor content is unchanged. Keyboard tests use Escape from the close button because native search controls can consume Escape to clear the query.

With the plugin as the working directory and T and ROOT pointing to this ticket and the repository, run make-commercial-sia-example.py using Python, then verify-source-report.mjs, test-terms-mobile.mjs and test-terms-history.mjs using Node. The two browser checks use the installed Chrome with a simulated touch viewport of 390 by 844 CSS pixels. The selected GAEB, ÖNORM, E1S and CRBX files passed the shared JSON schema with 36, 34, 38 and 38 fields respectively. All four displayed without horizontal overflow, found the expected amount and exported their workbook. Malformed XML produced an error. Opening the illustrated X83 directly and from History preserved its 1,931 bytes. These checks cover selected examples on macOS.
