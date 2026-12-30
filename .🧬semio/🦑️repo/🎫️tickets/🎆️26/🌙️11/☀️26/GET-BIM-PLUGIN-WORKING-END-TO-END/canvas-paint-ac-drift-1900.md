# Canvas paint ac drift

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts`

Plan ac prior live SHA-256 `3931590b470cb26601a2629d6144dabdd73922c55791563d1109be12c96cec67`; current live SHA-256 `671577f1d8175ccd7e8b8e44482d78f48f73cf44a8a5f521433a38715785f713`; plan ac proposed SHA-256 `f9d51dc43de6c3b3b9ffe2a6b9e65380e38388d24a6f743588d09043b6f61889`; current NEXT SHA-256 `1fd312f762597808da50b2bc26fa9bca16d768095e9615c61afa6e1a8dbf734e`; new proposed SHA-256 `d9490452804dce06881510f8772cf189d3383c5791fc57609dfaec9a49e15c6f`.

The full base is reconstructed exactly by taking current live and substituting the ac object version of `canvasContentBox` between its unique function and next docstring anchors. This matches the pinned ac base hash. Live independently changes that bounding-box implementation; ac adds optional text minimum/pivot and the corresponding paint operation. The proposed bytes retain the complete newer live function, as well as the earlier path cache and ac additions.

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

Do not defer this paint file alone: ac stages its paint tests and minimum-text fixture in the same part and ac/01 emits `minPixelSize` and `pivot` in the BIM plan. In `20261229T185937113Z-44555-wddspk`, direct execution of current live `drawSceneNode` with the exact staged fixture and Three.js matrix oracle produced 0.75, 5 and 5 CSS pixels where 9 were expected (three failures out of four). In `20261229T190008219Z-45852-dgppi8`, the full hash-verified proposed bytes were transpiled and loaded in memory, using real local imports, and the same four vectors all matched floor and pivot. No source copy was written. These are isolated functional checks, not a full stage typecheck, application build or browser proof. Include the reconciled paint in the next exact batch; deferring it safely would require separately carrying and gating the entire dependent feature and tests, which has not been established here. Recheck all hashes and live bases before applying. No source or stage was changed.
