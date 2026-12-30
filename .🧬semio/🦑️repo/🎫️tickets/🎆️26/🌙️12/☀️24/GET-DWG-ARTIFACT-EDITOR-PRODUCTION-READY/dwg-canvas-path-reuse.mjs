const scenePath = `/** 🧰️ Builds paths once per immutable segment array in a decoded canvas scene. */
export function createScenePathReader(): typeof buildScenePath {
  const paths = new WeakMap<readonly PathSegment[], Path2D>();
  return segments => {
    if (!segments?.length) return null;
    const cached = paths.get(segments);
    if (cached) return cached;
    const path = buildScenePath(segments);
    if (path) paths.set(segments,path);
    return path;
  };
}

`;

const paint = [
  ["function applySceneTransform",scenePath+"function applySceneTransform"],
  ["inks?: CanvasInkPalette): void {\n  if (!layer.image)", "inks?: CanvasInkPalette, readPath = buildScenePath): void {\n  if (!layer.image)"],
  ["inks, original);\n  ctx.restore();","inks, original, readPath);\n  ctx.restore();"],
  ["inks?: CanvasInkPalette, original?: HTMLImageElement): void {","inks?: CanvasInkPalette, original?: HTMLImageElement, readPath = buildScenePath): void {"],
  ["inks, original);\n    ctx.restore();","inks, original, readPath);\n    ctx.restore();"],
  ["const clip = buildScenePath(shape.segments);","const clip = readPath(shape.segments);"],
  ["const path = buildScenePath(layer.segments);","const path = readPath(layer.segments);"],
];
const session = [
  ["import { canvasImageSource,", "import { canvasImageSource, createScenePathReader,"],
  ["readonly layers: CanvasLayerRecord[] } | null", "readonly layers: CanvasLayerRecord[]; readonly readPath: ReturnType<typeof createScenePathReader> } | null"],
  ["this.parsedLayers = { json, layers };","this.parsedLayers = { json, layers, readPath: createScenePathReader() };"],
  ["const records = this.parseLayers();\n    const rasterSources", "const records = this.parseLayers();\n    const readPath = this.parsedLayers?.readPath;\n    const rasterSources"],
  ["sharp, this.imageCache, dpr, rasterSources, inks);","sharp, this.imageCache, dpr, rasterSources, inks, readPath);"],
  ["else drawSceneNode(ctx, layer, this.imageCache, dpr, rasterSources, inks);","else drawSceneNode(ctx, layer, this.imageCache, dpr, rasterSources, inks, undefined, readPath);"],
];

/** 🧩️ Prepares a candidate source overlay without changing the shared checkout. */
export function preparedCanvasSource(kind,live) {
  const replacements = {paint,session}[kind];
  if (!replacements) throw Error("unknown canvas source: "+kind);
  for (const [before,after] of replacements) {
    const index = live.indexOf(before);
    if (index < 0 || live.indexOf(before,index+before.length) !== -1) throw Error("canvas candidate source changed at "+before);
    live = live.slice(0,index)+after+live.slice(index+before.length);
  }
  return live;
}
