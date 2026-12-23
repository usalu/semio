/** ⏱️ Path segments one stroke preview frame draws at 2,000 points: hard brush (new segment only) against soft brush (whole path). */
const tools = await import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/🟦️.ts");
const path = Array.from({ length: 2000 }, (_, index) => [index, index] as [number, number]);
for (const hardness of [1, 0]) {
  const style = tools.strokePreview("brush", { target: "pixels", color: "#000000", maskValue: 0, opacity: 1, hardness });
  let segments = 0;
  const context = { beginPath() {}, moveTo() {}, lineTo() { segments++; }, stroke() {} } as unknown as CanvasRenderingContext2D;
  tools.paintStrokePreview(context, style, path, tools.redrawsWholePath(style, false) ? 0 : path.length - 2, 24, {});
  console.log(`hardness ${hardness}: ${segments} lineTo calls in the frame after point 2000`);
}
