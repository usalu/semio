# Renderer source linkage, December 28

At 08:41 UTC the source linker found three imported modules absent from the shared tree. The missing entries affected the 3D viewport, 2D ink input and clipboard activation. None was present at the same path in the archived source.

The 2D and 3D viewports now use the same held-input queue as shell commands. Held gestures keep the original coordinates and modifiers and require the original mounted surface at delivery. An activity change, a remounted owner or a retired viewport invalidates delivery. Interactive controls keep their own input, including a cancel button. The neutral gesture fixture checks the order and coordinates through a real DOM event implementation and a real input barrier.

The HTML-only clipboard path now reads an inert table fragment and emits escaped tab-separated text. The independent d3-dsv formatter agrees on authored content with newlines, quotes, empty cells and nonbreaking spaces. Clipboard reads are bounded before parsing.

At 08:45 UTC the source linker traversed 2,453 modules and reported no unresolved imports. The held viewport, HTML table and picked-media runs passed 8/8. This check covers source links and the memory DOM. Chromium replay, actual pointer capture and the managed channel 28 package remain pending.

## 10:07 UTC shared review menu

The shared refactor left the event feed, graph timeline and diff view importing a missing review-menu module. The restored hook uses the existing surface request and menu mapping contracts. It retains the feed entry hit, the viewport coordinates, the surface-scoped action callback and the localized menu title. Stale menu replies are retired when another request wins or the owner changes.

The Event Feed suite passed five tests across three files in Vitest and jsdom. The new flow uses a neutral JSON fixture, fires an actual entry context event through Testing Library, checks all request fields, selects a menu row and checks its addressed dispatch. A second test controls asynchronous reply order and verifies that the newest menu stays active. The source linker accepted all three restored review imports, with two independently missing paint preview exports remaining at the time of this check.
