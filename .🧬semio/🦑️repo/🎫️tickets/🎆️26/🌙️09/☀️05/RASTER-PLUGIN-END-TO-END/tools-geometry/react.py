def edit(p,old,new,count=1):
    s=open(p,encoding='utf-8').read()
    assert s.count(old)==count,(p,old,s.count(old))
    open(p,'w',encoding='utf-8').write(s.replace(old,new))
h='🟦️.ts'
s=open(h,encoding='utf-8').read()
a=s.index('/** 🖼️ The crop tool\'s first rectangle'); b=s.index('/** 🙈️ The paint document')
s=s[:a]+'''/** 🖼️ The document canvas in whole pixels: the crop tool's first rectangle and the frame a preview is dimmed outside of. */
export function documentCanvas(documentJson: string): CropRect | null {
  try {
    const canvas = (JSON.parse(documentJson) as { canvas?: CropRect }).canvas;
    return canvas && canvas.width > 0 && canvas.height > 0 ? { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height } : null;
  } catch {
    return null;
  }
}

/** 🕳️ The image key of a previewed layer's pixels without the lifted selection. */
export const REMAINDER_KEY = "transform:remainder";
/** 🎭️ What a preview takes out of the composite: whole layers, or the selected pixels of one layer (`png` is what stays). */
export type TransformPreview = Readonly<{ hidden: readonly string[]; punched: Readonly<{ layerId: string; png: Uint8Array }> | null }>;

/** 🕳️ The paint document with one layer showing the image uploaded under `REMAINDER_KEY`. */
export function punchPreviewed(documentJson: string, layerId: string): string {
  const punch = (layers: Layer[]): Layer[] => layers.map(layer => ({ ...layer, ...(layer.id === layerId && layer.kind === "pixel" ? { imageKey: REMAINDER_KEY } : {}), ...(layer.children ? { children: punch(layer.children) } : {}) }));
  try {
    const document = JSON.parse(documentJson) as { layers?: Layer[] };
    return JSON.stringify({ ...document, layers: punch(document.layers ?? []) });
  } catch {
    return documentJson;
  }
}

'''+s[b:]
open(h,'w',encoding='utf-8').write(s)

p='🟦️.tsx'
edit(p,'initialState, isIdentity, keyStep, moveDelta, multiply, PIVOT_FOCUS, translation,','initialState, isIdentity, keyStep, moveDelta, multiply, PIVOT_FOCUS, surround, translation,')
edit(p,'import { canvasBounds, spanBounds, transformSubjects, type SelectionSpans, type Subject, type TransformTool } from "./🟦️.ts";','''import type { ObservedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { documentCanvas, spanBounds, transformSubjects, type SelectionSpans, type Subject, type TransformPreview, type TransformTool } from "./🟦️.ts";''')
s=open(p,encoding='utf-8').read()
a=s.index('async function lift('); b=s.index('export function TransformOverlay(')
s=s[:a]+'''const encode = (canvas: HTMLCanvasElement): Promise<Uint8Array | null> => new Promise(resolve => canvas.toBlob(blob => { if (blob) void blob.arrayBuffer().then(buffer => resolve(new Uint8Array(buffer))); else resolve(null); }, "image/png"));

/** ✂️ Splits a layer's picture into the selected pixels and what stays behind, a slice of the selection at a time. */
async function lift(bitmap: ImageBitmap, selection: SelectionSpans, signal: AbortSignal): Promise<Readonly<{ lifted: HTMLCanvasElement; remainder: Uint8Array }> | null> {
  const box = spanBounds(selection);
  if (!box || bitmap.width !== selection.width || bitmap.height !== selection.height) return null;
  const whole = document.createElement("canvas"), lifted = document.createElement("canvas");
  whole.width = bitmap.width; whole.height = bitmap.height; lifted.width = box.width; lifted.height = box.height;
  const source = whole.getContext("2d", { willReadFrequently: true }), target = lifted.getContext("2d");
  if (!source || !target) return null;
  source.drawImage(bitmap, 0, 0);
  const stays = source.getImageData(0, 0, bitmap.width, bitmap.height), moves = source.getImageData(box.x, box.y, box.width, box.height);
  const coverage = new Uint8Array(box.width * box.height);
  let budget = 0;
  for (const span of selection.spans) {
    for (let index = span.start; index < span.start + span.length; index++) {
      const x = (index % selection.width) - box.x, y = Math.floor(index / selection.width) - box.y;
      if (x >= 0 && y >= 0 && x < box.width && y < box.height) coverage[y * box.width + x] = span.coverage;
      stays.data[index * 4 + 3] = Math.round((stays.data[index * 4 + 3]! * (255 - span.coverage)) / 255);
      if (++budget % 262144 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
      if (signal.aborted) return null;
    }
  }
  for (let at = 0; at < coverage.length; at++) moves.data[at * 4 + 3] = Math.round((moves.data[at * 4 + 3]! * coverage[at]!) / 255);
  target.putImageData(moves, 0, 0);
  source.putImageData(stays, 0, 0);
  const remainder = await encode(whole);
  return remainder && !signal.aborted ? { lifted, remainder } : null;
}

'''+s[b:]
open(p,'w',encoding='utf-8').write(s)
edit(p,'onWheel, onPreviewHidden, snap = point => point }: {','onWheel, onPreview, snap = point => point }: {')
edit(p,'  readonly camera: RefObject<{ x: number; y: number; zoom: number }>;','  readonly camera: ObservedCameraRefV1;')
edit(p,'  readonly onPreviewHidden: (ids: readonly string[]) => void;','  readonly onPreview: (preview: TransformPreview) => void;')
edit(p,'const bounds = useMemo(() => (tool === "transformCrop" ? canvasBounds(documentJson, assetExtentsJson) : null), [documentJson, assetExtentsJson, tool]);','''const page = useMemo(() => documentCanvas(documentJson), [documentJson]);
  const bounds = tool === "transformCrop" ? page : null;''')
edit(p,'  const bitmaps = useRef(new Map<string, CanvasImageSource>());\n','''  const bitmaps = useRef(new Map<string, CanvasImageSource>());
  const remainders = useRef(new Map<string, Uint8Array>());
  useEffect(() => camera.subscribe(() => setRedraw(value => value + 1)), [camera]);
''')
s=open(p,encoding='utf-8').read()
a=s.index('  const hidden = moved ? '); b=s.index('  useEffect(() => {\n    if (!moved) return;')
s=s[:a]+'''  const hidden = moved ? subjects.filter(subject => !subject.selection).map(subject => subject.layerId) : [];
  const punchedSubject = moved ? subjects.find(subject => subject.selection === "pixels") : undefined;
  const png = punchedSubject && remainders.current.get(`selection:${pixelSelectionJson}`);
  const previewKey = JSON.stringify([documentJson.length, hidden, png ? punchedSubject.layerId : null, pixelSelectionJson?.length]);
  useEffect(() => { onPreview({ hidden, punched: png ? { layerId: punchedSubject.layerId, png } : null }); }, [previewKey, documentJson, png]);
  useEffect(() => () => onPreview({ hidden: [], punched: null }), []);
'''+s[b:]
open(p,'w',encoding='utf-8').write(s)
edit(p,'''          const source = subject.selection && selection ? await lift(bitmap, selection, controller.signal) : bitmap;
          if (controller.signal.aborted) return;''','''          const split = subject.selection && selection ? await lift(bitmap, selection, controller.signal) : null;
          if (controller.signal.aborted) return;
          if (split) remainders.current.set(key, split.remainder);
          const source = subject.selection ? split?.lifted : bitmap;''')
edit(p,'''      context.beginPath(); context.rect(0, 0, area.width, area.height); context.rect(left, top, right - left, bottom - top); context.fill("evenodd");''','''      for (const [x0, y0, x1, y1] of surround([left, top, right, bottom], [area.width, area.height])) context.fillRect(x0, y0, x1 - x0, y1 - y0);''')
edit(p,'''    for (const subject of subjects) {
      const full = multiply(screen, multiply(subject.world, multiply(state.delta, subject.frame.placement)));
      if (moved) {
        for (const picture of subject.images) {
          const source = bitmaps.current.get(subject.selection ? `selection:${pixelSelectionJson}` : picture.key);
          if (!source) continue;
          base();
          context.transform(...(multiply(full, picture.placement) as [number, number, number, number, number, number]));
          context.drawImage(source, 0, 0);
        }
      }
      base();
      const points''','''    const onScreen = (subject: Subject) => multiply(screen, multiply(subject.world, multiply(state.delta, subject.frame.placement)));
    for (const subject of moved ? subjects : []) {
      for (const picture of subject.images) {
        const source = bitmaps.current.get(subject.selection ? `selection:${pixelSelectionJson}` : picture.key);
        if (!source) continue;
        base();
        context.transform(...(multiply(onScreen(subject), picture.placement) as [number, number, number, number, number, number]));
        context.drawImage(source, 0, 0);
      }
    }
    if (page) {
      base();
      context.globalCompositeOperation = "source-atop";
      context.fillStyle = "rgba(0,0,0,0.47)";
      const [left, top] = apply(screen, [page.x, page.y]), [right, bottom] = apply(screen, [page.x + page.width, page.y + page.height]);
      for (const [x0, y0, x1, y1] of surround([left, top, right, bottom], [area.width, area.height])) context.fillRect(x0, y0, x1 - x0, y1 - y0);
      context.globalCompositeOperation = "source-over";
    }
    for (const subject of subjects) {
      const full = onScreen(subject);
      base();
      const points''')
edit(p,'}, [subjectKey, current.state, current.crop, focus, redraw, camera.current?.x, camera.current?.y, camera.current?.zoom]);','}, [subjectKey, current.state, current.crop, focus, redraw, page]);')
