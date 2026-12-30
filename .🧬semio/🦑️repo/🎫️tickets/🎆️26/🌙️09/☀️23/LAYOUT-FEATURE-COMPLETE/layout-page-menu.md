# Page-list arrangement uses the authoring window

The Artifact panel has a Pages tree. A page row's context menu offers Duplicate Page, Move Page Up, Move Page Down and Delete Page. The interpreted tree uses the same row hit and program menu for right-click, Shift+F10 and the Menu key. The page row uses its stable page ID. The arrangement reducer already respects a supplied page ID, and the page copy keeps its existing independent stories and Undo group.

The menu's Active Page entry already addresses the last-focused Layout window. The arrangement entries supplied a page ID alone. With Preview focused, the host consequently routed those entries to the read-only Preview, whose native scope rejects arrangement. The live Layout menu now sends an explicit mounted Blueprint for all arrangement entries. It prefers a focused Blueprint, then an explicitly addressed Blueprint, and falls back to the first Blueprint. With only Preview present, the page menu offers navigation and leaves editing unavailable. Page navigation retains the original focused-window target.

The existing language-neutral menu fixture now covers both addresses independently, with Preview focus, stale focus, an addressed alternate Blueprint, Preview-only and zero windows. The native application companion asserts the actual organized menu, the clicked page argument, all four operation rows and their owner. The independent Lodash priority oracle runs the produced argument shape through the actual shell's input router. Before the fix it reproduced the wrong Preview target for Duplicate Page (`20261227T114224601Z-68394-vbm4la`). After the fix all seven cases passed, and JSDOM executed the real interpreted keyboard handler to compare right-click, Shift+F10 and Menu key row hits (`20261227T114411108Z-75489-klfeic`). The changed Rust files parsed with the repository's Rust grammar (`20261227T114324810Z-72450-0azmz6`). The full application Rust companion and Chromium journey need a live-source build.

## Physical browser acceptance

1. Open a Demo document with two pages. Show Artifact and focus the separate Preview tab using `[data-slot="mode-dock-tab"][data-window-id*="preview" i]`. Note the current Blueprint and Preview page values.
2. Right-click the visible page tree item `[role="treeitem"][id$="/layout-document.page.page-2"]` while Blueprint is on page 1. Choose **Duplicate Page** from the visible menu. Verify a new row follows page 2 and Blueprint shows the copied page. Confirm Preview remains on its original page. Undo and confirm the exact original order and content.
3. Focus that same page tree item and press Shift+F10. Choose **Move Page Up** from the menu using the keyboard. Verify page 2 precedes page 1, and Undo restores the original order. Repeat with the Menu key where the keyboard exposes it.
4. Close the Blueprint while Preview remains open. Open the page menu, verify **Active Page** is available and the four authoring entries are absent. Reopen Blueprint and check all four are available again.

The proof-of-concept cuts are held independently and do not include this live correction.
