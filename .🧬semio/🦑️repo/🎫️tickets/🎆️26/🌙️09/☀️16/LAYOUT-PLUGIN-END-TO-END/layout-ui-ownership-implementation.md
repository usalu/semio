# Layout app and window ownership

## Implemented in source

- Add Page, Patch Page, Patch Frame and Catalogue Drop commit shared document changes through app commands. The canvas context menu resolves Add Page through the command registry. Inspection and the Catalogue dispatch through the program’s declared command lookup.
- Blueprint transform streams and cancellation are local actions. Their commit commands own the shared geometry update. The renderer must carry an explicit scene route so apps that use a different gesture declaration keep their authored routing.
- The editor publishes a Page option for the exact Blueprint or Preview window instance. Both window kinds explicitly own the action that applies the setting. The existing camera action remains window-addressed. The canvas body stays dedicated to the Blueprint or Preview drawing.
- Preflight uses an app command because it changes shared selection. It chooses the focused Layout canvas, then the first Blueprint, then the first remaining Layout canvas. It carries that explicit window into page navigation. An issue without a window stays readable.
- Select and Transform are Blueprint utilities. Layout currently has no persistent workflow spanning multiple windows that needs an app Tool. The panels are shell content with separate purposes.

## Verification so far

The independent SQLite scope test failed while page, frame and gesture commit IDs were window actions. It now passes 24 assertions against the neutral ownership fixture, including the Preflight selection oracle. The native tests use the same fixture in the assembled app and actual context menu. The Page fixture separately passed Ajv and SQLite. The real Chromium journey now checks the published Blueprint and Preview selectors independently and chooses Add Page from the app command palette. Those runtime assertions await the rebuilt guest.

The previous real guest reached painted Blueprint and Preview and exact Demo rows. The new ownership behavior, the export repairs and the viewer option have yet to pass a browser journey. The editor change covers two independently addressed windows. The read-only viewer now has source for its own Page action, retained window-config publication and selected-page rendering. Native and browser verification are still outstanding.

## Shared framework commands

History and clipboard still use framework-owned action wire routes. History already has typed store operations, but its registered UI bridge checks action strings. Clipboard currently handles its fragment, system transfer and native input carrier only on the action route. Migration needs the typed app command owner and both renderers to route those effects through the existing retained jobs while preserving keyboard, history, and context-menu behavior. A Layout-only declaration would skip required clipboard routing.

## Publication verification

The verification harness compares the browser receipt with the raw component and transpile receipts, checks eight authored editor and viewer source digests, and checks the served descriptor, bridge and WebAssembly cores before launching Chromium. It rejected the previous publication at the first changed source digest. The new publication has yet to complete. A separate Viewer browser driver exercises role switching, a published Page change, different canvas pixels, and restoring the original page.

The editor browser driver compares decoded canvas pixels when applying the Page option. It requires the targeted Blueprint canvas to repaint and checks that Preview retains both its published page and its baseline paint. The Viewer driver uses the same independent pixel oracle to verify a changed page and restore its baseline. All five media-oracle tests and both browser syntax checks passed. The real browser checks remain pending publication.
