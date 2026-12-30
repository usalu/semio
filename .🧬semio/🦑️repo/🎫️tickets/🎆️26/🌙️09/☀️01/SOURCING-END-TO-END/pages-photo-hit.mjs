const fractions = [0.5, 0.3, 0.7, 0.1, 0.9];

/** 🎯️ Clicks only after the actual viewport hit handler identifies the requested plane. */
export async function clickObservedPhoto(page, canvas, referenceId, signal) {
  let attempts = 0;
  for (let pass = 0; pass < 2; pass++) {
    signal?.throwIfAborted();
    const box = await canvas.boundingBox({ timeout: 5000 });
    if (!box || box.width < 32 || box.height < 32) throw new Error("The photo preview has no usable canvas");
    for (const row of fractions) for (const column of fractions) {
      signal?.throwIfAborted();
      const x = box.x + box.width * column, y = box.y + box.height * row;
      await page.mouse.move(x, y);
      attempts++;
      const reached = await canvas.evaluate((surfaceCanvas, hit) => {
        const host = surfaceCanvas.closest(".semio-world-3d-host");
        const pointerTarget = surfaceCanvas.ownerDocument.elementFromPoint(hit.x, hit.y);
        return host?.getAttribute("data-viewport-reference-hit") === hit.referenceId &&
          pointerTarget !== null && pointerTarget !== host && host.contains(pointerTarget) && pointerTarget.contains(surfaceCanvas);
      }, { x, y, referenceId });
      if (reached) {
        signal?.throwIfAborted();
        await page.mouse.click(x, y, { button: "left" });
        return { referenceId, attempts };
      }
    }
  }
  throw new Error(`The photo preview reported no pointer hit for ${referenceId} among ${attempts} canvas points`);
}
