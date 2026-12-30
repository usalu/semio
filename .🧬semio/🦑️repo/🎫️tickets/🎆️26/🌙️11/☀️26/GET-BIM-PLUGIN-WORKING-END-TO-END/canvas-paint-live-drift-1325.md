# 🎨️ Canvas paint source reconciliation

Path `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts`

Prior live SHA-256 `afb4c9c7cccd19a6a3d9ed5188b22bab9bb62efefc3285b8d0683e57b828ff45`; current live SHA-256 `3931590b470cb26601a2629d6144dabdd73922c55791563d1109be12c96cec67`; proposed SHA-256 `f9d51dc43de6c3b3b9ffe2a6b9e65380e38388d24a6f743588d09043b6f61889`; reviewed overlay SHA-256 `39efd72f7fbb68129942f24fe1cf4eb2cd8993ece7d140ff94fc8e7513f08838`; current NEXT SHA-256 `1fd312f762597808da50b2bc26fa9bca16d768095e9615c61afa6e1a8dbf734e`.

Removing the concurrent WeakMap path cache and reversing its two call sites reconstructs the complete prior live file byte for byte. The overlay contains the text-size floor and device-pixel scale documentation, plus an accidental second `CanvasSceneNode.text` declaration. The proposal keeps the active path cache and uses one text declaration containing the two optional fields. The complete overlay is reconstructed byte for byte from the prior file by adding the old and new declaration together, updating the scale comment and inserting the sizing block.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts
@@ -49,7 +49,8 @@
   readonly visible?: boolean;
   /** 📌️ `x`/`y` and lengths are CSS px from the viewport's top left corner, whatever the camera shows. */
   readonly viewportAnchored?: boolean;
-  readonly text?: { readonly content?: string; readonly size?: number; readonly fontFamily: "Anta"|"Kelly Slab"|"Share Tech Mono"|"Noto Emoji" };
+  /** `minPixelSize` is the smallest size the text is drawn at in CSS px, whatever the camera shows; it grows about the point `pivot` right of `x` on its first baseline. */
+  readonly text?: { readonly content?: string; readonly size?: number; readonly fontFamily: "Anta"|"Kelly Slab"|"Share Tech Mono"|"Noto Emoji"; readonly minPixelSize?: number; readonly pivot?: number };
   /** `crop` is the shown part `[left, top, width, height]` of the image as fractions of its pixels; `originalWindow` is the
    * same for the stored original `src` was cut from. */
   readonly image?: { readonly assetId?: string; readonly src?: string; readonly width?: number; readonly height?: number; readonly crop?: readonly [number, number, number, number]; readonly originalWindow?: readonly [number, number, number, number] };
@@ -163,7 +164,7 @@
   return Boolean(image?.complete) && (image?.naturalWidth ?? 0) > 0;
 }
 
-/** 📏️ The factor a local stroke length is divided by so it spans `stroke.width` CSS px whatever the camera and node transform: `√|det|` of the current matrix over the pixel ratio. */
+/** 📏️ The factor a local stroke length is divided by so it spans `stroke.width` CSS px whatever the camera and node transform, and the CSS px one local unit covers: `√|det|` of the current matrix over the pixel ratio. */
 function screenSpaceStrokeScale(ctx: CanvasRenderingContext2D, pixelRatio: number): number {
   const { a, b, c, d } = ctx.getTransform();
   const scale = Math.sqrt(Math.abs(a * d - b * c)) / pixelRatio;
@@ -267,6 +268,13 @@
     ctx.font = `${size}px "${layer.text.fontFamily}"`;
     ctx.textBaseline = "alphabetic";
     ctx.textAlign = "left";
+    const floor = layer.text.minPixelSize, grow = floor === undefined ? 1 : Math.max(1, floor / (size * screenSpaceStrokeScale(ctx, pixelRatio)));
+    if (grow > 1) {
+      const x = (layer.x ?? 0) + (layer.text.pivot ?? 0), y = (layer.y ?? 0) + size;
+      ctx.translate(x, y);
+      ctx.scale(grow, grow);
+      ctx.translate(-x, -y);
+    }
     let index = 0;
     for (const line of drawingTextLines(layer.text.content)) {
       const baseline = (layer.y ?? 0) + size + index++ * size * DRAWING_TEXT_LINE_HEIGHT;
```
