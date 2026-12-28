/** 📸️ Reads canvas pixels without compositing unrelated DOM overlays. */
export async function canvasPixelsV1(canvas) {
  const data = await canvas.evaluate(element => element.toDataURL("image/png"));
  if (!data.startsWith("data:image/png;base64,")) throw new Error("PNG canvas pixels required");
  return Buffer.from(data.slice("data:image/png;base64,".length), "base64");
}
