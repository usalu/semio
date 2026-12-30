# Authored and reader native link tab proof

Prepared separate source-host harness `🧪️link-tab-browser.html`, `.tsx`, `.mjs`, adapted from the table tab host and runner. It mounts actual `InkCanvasHost` with a committed text block containing two safe anchors, in author and reader scene modes. For each, it focuses the first link, sends trusted Tab and Shift+Tab, checks native focus, presses Enter, intercepts the destination locally and checks the popup URL plus absence of `inkApplyEvents` and page errors. It uses no guest and is not release proof; additional true Note guest testing remains necessary. The first link is programmatically focused to isolate descendant traversal rather than claiming entry into the canvas through a full shell tab order.

Node syntax check passed in `20261228T075021511Z-9544-f2rfg9`. No browser was started or test outcome observed. The earlier rich-link browser reservation remains separate.

The Chromium source-host run 20261228T075438842Z-46840-wuo4ub included Tab from the focused block to its first anchor, Shift+Tab back to the block, traversal of both links, and Enter opening the exact intercepted URL. Both author and reader passed with zero mutation actions. Starting at the block isolates the renderer, without claiming shell Tab ordering. The mounted editable-link accessibility description check also passed with the full source suite.

WebKit skipped a native link without an explicit tab stop (20261228T082826181Z-46525-nsmmev). With the committed safe link marked tabindex=0, WebKit passed the complete source-host author and reader focus/activation checks at 20261228T082855645Z-49103-ivzmdr. The browser results remain scoped to the renderer fixture.

The Firefox control trace 20261228T083111004Z-61354-yg39jv showed that trusted Enter generates a click with detail=1 and an empty pointer type. Recognizing the non-pointing-device activation preserved Firefox native Enter in both source-host modes (20261228T083213239Z-66667-4kpdjf). Chromium and WebKit had already passed the same author/reader journey.
