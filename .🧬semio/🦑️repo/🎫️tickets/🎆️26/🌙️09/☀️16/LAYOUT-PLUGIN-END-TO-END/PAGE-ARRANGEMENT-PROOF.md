# Browser acceptance for arranging a populated page

The opt-in `SEMIO_LAYOUT_PAGE_ARRANGEMENT_COVERAGE=1` Demo journey duplicates Page 1 using its Artifact context menu, moves the copy below Page 2 using its own menu, and renames the copy from the page Inspector. It verifies the Artifact row order and fresh identities for the three copied frames.

The Artifact Stories section must contain the original story and one newly minted story after duplication. The journey opens both through their Artifact rows and uses the Inspector's Story textbox to edit and reselect the copy. It then invokes Next Page in Preview twice, checking the reordered page IDs and that Blueprint keeps its own page selection. PDF.js checks that the exported pages contain the original story, no text on Page 2, and the edited story in that order. The expected values are in `page-arrangement.json`.

The bundled Demo includes a rectangle, text and an image frame. A separate example with an attached Drawing is needed to exercise Drawing-member duplication.

The journey passed its syntax check. The PDF.js check accepted an existing exported Demo PDF in its authored order and rejected the same file with reversed expectations in `20261229T140745336Z-24465-5wbmls`. Private-package run `20261229T140609528Z-21048-jxdm2m` painted the Demo and showed its expected page and frame IDs. The package exposed frame rows by ID and the selected-frame Story locator did not resolve. The revised journey follows the Artifact Stories disclosure and scopes the accessible textbox to the selected story's identity. Rerun `20261229T142047145Z-79866-tkszdm` targets the same private package.

That rerun reached the physical row right-click and exposed the React host fallback ordering defect. Against the 2845 guest, the page operations have their page and Blueprint arguments bound in the contextual menu and execute without a separate form. The fixture now checks for an English Row Menu, reads the dedicated global Story Inspector controls, and waits for the copied page to publish its name before renaming. The updated production host still needs to be paired with the guest for a full browser run.
