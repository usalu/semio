# Reviewing a large set of supporting files

Choose **Review files to save locally** in the import dialog. For more than 16 entries, search by file name, original path, position code or position title. The search compares Unicode-normalized, lowercase strings. A background worker returns up to 16 results per page. It keeps stable file indices while the query changes.

**Select page** checks entries in order while they fit the remaining allowance. The counter shows the full selection across searches and pages. **Clear page** removes visible checks. **Clear all** also removes hidden checks. The saved selection is limited to 64 files, 16 MiB each and 32 MiB in total. Previewing a file leaves its checkbox unchanged. Cancelling extraction clears the selection and leaves the import dialog available.

The [inventory notes](attachment-inventory.md) distinguish ordinary CRBX members from content required for verification. Other formats can still decode embedded data during initial inspection. The selection limits do not change the source readers' size limits.

## Evidence

- The language-neutral attachment-pages fixture used fflate to compare positions in the original ZIP directory, including nested paths and a decomposed accent in a position title.
- The large-selection browser fixture built 136 field notes and a handover record with fflate. Chrome traversed pages, reached 64 selections, found the nested handover record, verified it could not be added at capacity and cleared all selections from the filtered view. The axe WCAG A and AA scan reported no violations in that view.
- The test cancelled extraction during project creation, reopened review with zero files checked, selected the handover record and reloaded the saved bill. The export review listed that file alone. The preview matched its original text.
- The browser suite and [individual transfers](import-files.md) cover the tested examples. The 65,535-member test runs at the inventory level. It does not measure browser responsiveness with that many members.
