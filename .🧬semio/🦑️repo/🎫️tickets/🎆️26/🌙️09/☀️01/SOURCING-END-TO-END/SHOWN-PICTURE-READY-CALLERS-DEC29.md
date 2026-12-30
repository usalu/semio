# Shown-world pictureReady callers — Dec 29

One remaining constructor omits the newly required pictureReady: 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📷️capture-contract/🧪️registry.test.ts:11 defines read() without it, then passes that function to registry.show at lines 12, 18 and 20. The second fixture in the same file has pictureReady: true at line 36. Add the field to the first constructed row as appropriate for that test.

Bounded source search for ShownWorld3dV1, useShownWorld3dV1, createShownWorld3dV1, the global registry show calls and pictureReady found the only production useShownWorld3dV1 call in World3dHost with pictureReady supplied. Other matching test constructors include it directly or through shared state (World3dHost/🧪️tests/🖼️last-picture/🟦️.test.tsx:206,227–235,306). The two current-view fixtures and ticket camera-handoff are also updated. This is a static reference audit; no product edit, compiler or test was run.
