/** 📐️ The exported SVG with the pixel extent of its view box in place of the sheet's millimetres, so a rasterizer draws it at 1:1. */
export function pixelSized(markup: string): string {
  return markup.replace(/<svg\b[^>]*>/, (tag) => {
    const extent = tag.match(/ viewBox="\S+ \S+ (\S+) (\S+)"/);
    if (!extent || !/ width="[\d.]+mm"/.test(tag) || !/ height="[\d.]+mm"/.test(tag)) throw new Error("the SVG states no millimetre sheet extent");
    return tag.replace(/ width="[\d.]+mm"/, ` width="${extent[1]}"`).replace(/ height="[\d.]+mm"/, ` height="${extent[2]}"`);
  });
}
