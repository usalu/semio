# PDF outline visible-row path formatting

27 December 2026, 12:32 UTC.

The outline window still indexes the existing bounded preorder before handing the result to the virtual tree. The index stores sibling positions, parents and bookmark references. It retains an iterator for each open branch so a wide level does not first push every sibling. It constructs dotted identities and indentation depth only when the virtual tree requests a row. The displayed row key and all action targets reuse that one path.

Six vectors cover nested preorder, partial windows, truncation within a subtree, offset beyond the cap, empty outlines and sibling order above nine. Node vectors passed and the mounted source control changed from failing to passing. Independent pypdf and PyMuPDF workflows create and read the same outline trees and agree on every expected title and path. Pinned Rust parsed the mounted panel and type-checked the extracted indexing/path functions and fixture definitions without code generation.

The existing 4,096-row limit and positional bookmark actions remain. The next release still needs native and browser measurement, including a large bookmark tree and stale structural interaction.

## 12:37 UTC

The panel now adds a localized “first 4096” qualifier only when there are unconsumed bookmarks. The traversal checks the retained iterators directly, so no additional graph pass or hidden path construction is needed. Seven independent reader vectors cover exact-cap and truncated cases. [Wide import and window evidence](OUTLINE-WINDOW-OVER-4096-AUDIT-1234.md)
