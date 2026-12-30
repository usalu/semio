# Node tree live drift — 13:17 UTC

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` is hand-carried. Prior captured live SHA-256 `51b6895398fa4163858ff162a91d3e812c7ceb0ff83f1164737e2d377a66121e`; current live SHA-256 `4dc66471f05a4ad0992c4950154aa36bb870239e65050b8790bb8e8e21b2da5f`; reviewed overlay SHA-256 `6a3c0674fd62c013cbc8e38279c9e25ba2a4ce209df9898d68f0fcca49b6c359`; proposed SHA-256 `968a133e1bf8fe3339a7fe1bdd31085a67e4dc0bd9d25ec115963384627a7e49`.

Removing the single current-live `container` activation-binding framing condition reconstructs the exact prior captured hash. This proves that change is independent of the overlay changes. Retain the current framing condition and carry the overlay tree reader watcher import and effect. The reviewed patch below applies to exactly the current live bytes; the composer also pins overlay and complete result, so further edits fail closed.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx
@@ -94,6 +94,7 @@
   type TreeWalkContextV1,
   useTreeWindowContext,
   createTreeRevealV1,
+  watchTreeReaderInputV1,
   tableInlineSignV1,
   useTreeWindowObserver
 } from "../🪟️tree-windows/🟦️.ts";
@@ -367,13 +368,7 @@
   const reveal = revealRef.current ??= createTreeRevealV1();
   useEffect(() => {
     const root = rootRef.current;
-    if (!root) return;
-    const cancel = () => reveal.cancel();
-    const events = ["wheel", "pointerdown", "keydown", "touchstart"] as const;
-    for (const event of events) root.addEventListener(event, cancel, { passive: true, capture: true });
-    return () => {
-      for (const event of events) root.removeEventListener(event, cancel, true);
-    };
+    if (root) return watchTreeReaderInputV1(root, () => reveal.cancel());
   }, [reveal]);
   useEffect(() => {
     reveal.selected(domainIds);
```
