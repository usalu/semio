import os,shutil
base="/private/tmp/claude-501/s/220557786835/scratchpad"
C="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost"
def save(rel):
    d=os.path.join(base,"base",rel)
    if not os.path.exists(d): os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copyfile(os.path.join(base,"copy",rel),d)
def edit(rel,pairs):
    save(rel); p=os.path.join(base,"copy",rel); s=open(p).read()
    for old,new in pairs:
        assert s.count(old)==1,(rel,old[:80],s.count(old))
        s=s.replace(old,new)
    open(p,"w").write(s)

edit(C+"/🗂️layers-session/🟦️.ts",[
('''const MAX_ACTIVE_ORIGINAL_READS = 4;
''','''const MAX_ACTIVE_ORIGINAL_READS = 4;
/** 🧮️ Decoded RGBA bytes all held document originals together may occupy; every wanted original gets an equal share. */
export const MAX_ORIGINAL_BITMAP_BYTES = 256 * 1024 * 1024;
/** 🔬️ The smallest share of its pixel extent an original is decoded at. */
const MIN_ORIGINAL_SCALE = 1 / 64;
'''),
('''const PENDING_SELECTION_TTL_MS = 1500;
''','''const PENDING_SELECTION_TTL_MS = 1500;

/** 🖼️ One decoded original: its bitmap, the pixel extent of the file and the share of that extent it was decoded at. */
interface CanvasOriginalBitmap { readonly bitmap: ImageBitmap; readonly width: number; readonly height: number; readonly scale: number }
/** 🎯️ One original the scene shows and the layers that show it. */
interface CanvasOriginalWanted { readonly selector: CanvasOriginalSelector; readonly layers: CanvasLayerRecord[] }
/** 🧾️ What a frame needs of a scene, derived once per parsed scene so that a repaint does not walk it again. */
interface CanvasSceneDigest { readonly records: readonly CanvasLayerRecord[]; readonly meta: CanvasLayerRecord | undefined; readonly layers: readonly CanvasLayerRecord[]; readonly touchHandles: readonly (readonly [number, number])[]; readonly originals: readonly CanvasLayerRecord[] }
'''),
('''  private originalWanted = new Map<string, CanvasOriginalSelector>();
  private readonly originalImages = new Map<string, AbortController>();
  private readonly originalCacheKeys = new Set<string>();
''','''  private originalWanted = new Map<string, CanvasOriginalWanted>();
  private readonly originalImages = new Map<string, AbortController>();
  private readonly originalBitmaps = new Map<string, CanvasOriginalBitmap>();
  private digested: CanvasSceneDigest | null = null;
'''),
('''  private readonly readRasterSourcesJson?: () => string | null | undefined;
  constructor(''','''  private readonly readRasterSourcesJson?: () => string | null | undefined;
  private readonly readEmptyLabel: () => string;
  constructor('''),
('''    originalPort: CanvasOriginalPort | null = null,
  ) {
''','''    originalPort: CanvasOriginalPort | null = null,
    readEmptyLabel: () => string = () => "",
  ) {
    this.readEmptyLabel = readEmptyLabel;
'''),
('''    this.parsedRasterSources = null;
    this.disposeOriginals();
''','''    this.parsedRasterSources = null;
    this.digested = null;
    this.disposeOriginals();
'''),
('''  private rasterSources(): ReadonlyMap<string, string> | undefined {''','''  private digest(): CanvasSceneDigest {
    const records = this.parseLayers();
    if (this.digested?.records === records) return this.digested;
    const layers = records.filter((record) => record.role !== "meta");
    this.digested = {
      records,
      meta: records.find((record) => record.role === "meta"),
      layers,
      touchHandles: records.flatMap((record) => record.role === "meta" ? record.touchHandles ?? [] : []),
      originals: layers.filter((layer) => layer.visible !== false && layer.documentOriginal),
    };
    return this.digested;
  }

  private rasterSources(): ReadonlyMap<string, string> | undefined {'''),
('''    this.syncOriginals(layers);
    for (const key of this.imageCache.keys()) {
      if (!urls.has(key) && !this.originalCacheKeys.has(key)) this.imageCache.delete(key);
    }''','''    this.syncOriginals(this.digest().originals);
    for (const key of this.imageCache.keys()) {
      if (!urls.has(key)) this.imageCache.delete(key);
    }'''),
('''    for (const key of this.originalCacheKeys) this.imageCache.delete(key);
    this.originalCacheKeys.clear();
    this.failedOriginals.clear();''','''    for (const held of this.originalBitmaps.values()) held.bitmap.close();
    this.originalBitmaps.clear();
    this.failedOriginals.clear();'''),
('''  private syncOriginals(layers: readonly CanvasLayerRecord[]): void {
    this.originalWanted = new Map();
    for (const layer of layers) {
      if (layer.visible !== false && layer.role !== "meta" && layer.documentOriginal) this.originalWanted.set(this.originalKey(layer.documentOriginal), layer.documentOriginal);
    }''','''  private syncOriginals(originals: readonly CanvasLayerRecord[]): void {
    this.originalWanted = new Map();
    for (const layer of originals) {
      const key = this.originalKey(layer.documentOriginal!);
      const wanted = this.originalWanted.get(key);
      if (wanted) wanted.layers.push(layer);
      else this.originalWanted.set(key, { selector: layer.documentOriginal!, layers: [layer] });
    }'''),
('''    for (const key of this.originalCacheKeys) {
      if (this.originalWanted.has(key)) continue;
      this.originalCacheKeys.delete(key);
      this.imageCache.delete(key);
    }''','''    for (const [key, held] of this.originalBitmaps) {
      if (this.originalWanted.has(key)) continue;
      held.bitmap.close();
      this.originalBitmaps.delete(key);
    }'''),
('''    for (const [key, selector] of this.originalWanted) {
      if (this.originalImages.size >= MAX_ACTIVE_ORIGINAL_READS) return;
      if (this.originalImages.has(key) || this.originalCacheKeys.has(key) || this.failedOriginals.has(key)) continue;
      const controller = new AbortController();
      this.originalImages.set(key, controller);
      void this.decodeOriginal(port, selector, controller.signal).then(''','''    for (const [key, wanted] of this.originalWanted) {
      if (this.originalImages.size >= MAX_ACTIVE_ORIGINAL_READS) return;
      if (this.originalImages.has(key) || this.failedOriginals.has(key) || this.originalFits(key, this.originalBitmaps.get(key))) continue;
      const controller = new AbortController();
      this.originalImages.set(key, controller);
      void this.decodeOriginal(port, key, wanted.selector, controller.signal).then('''),
('''  private async decodeOriginal(port: CanvasOriginalPort, selector: CanvasOriginalSelector, signal: AbortSignal): Promise<HTMLImageElement> {
    const bytes = await readCanvasOriginal(port, selector, signal);
    signal.throwIfAborted();
    const url = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: canvasOriginalImageInfo(bytes).mediaType }));
    try {
      const image = new Image();
      image.decoding = "async";
      image.src = url;
      await image.decode();
      return image;
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  private settleOriginal(key: string, controller: AbortController, image: HTMLImageElement | null): void {
    if (this.originalImages.get(key) !== controller) return;
    this.originalImages.delete(key);
    if (image && this.originalPort?.isCurrent()) {
      this.imageCache.set(key, image);
      this.originalCacheKeys.add(key);
      this.revision++;
      if (this.canvas) this.frame.request();
    } else this.failedOriginals.add(key);
    this.startOriginalReads();
  }''','''  /** 🎚️ The share of its pixel extent the original of `key` is decoded at: enough for the device pixels its largest layer covers (`needed`), in halvings, and never past its share of the byte budget (`allowed`). */
  private originalScales(key: string, width: number, height: number): { readonly needed: number; readonly allowed: number } {
    const density = (this.camera.zoom || 1) * this.dpr;
    let covered = 0;
    for (const layer of this.originalWanted.get(key)?.layers ?? []) covered = Math.max(covered, ((layer.width ?? width) * density) / width, ((layer.height ?? height) * density) / height);
    const share = Math.sqrt(MAX_ORIGINAL_BITMAP_BYTES / Math.max(1, this.originalWanted.size) / (width * height * 4));
    const allowed = Math.min(1, 2 ** Math.floor(Math.log2(share)));
    return { needed: Math.min(allowed, 2 ** Math.ceil(Math.log2(Math.max(covered, MIN_ORIGINAL_SCALE)))), allowed };
  }

  private originalFits(key: string, held: CanvasOriginalBitmap | undefined): boolean {
    if (!held) return false;
    const { needed, allowed } = this.originalScales(key, held.width, held.height);
    return held.scale >= needed && held.scale <= allowed;
  }

  private async decodeOriginal(port: CanvasOriginalPort, key: string, selector: CanvasOriginalSelector, signal: AbortSignal): Promise<CanvasOriginalBitmap> {
    const bytes = await readCanvasOriginal(port, selector, signal);
    signal.throwIfAborted();
    const { mediaType, width, height } = canvasOriginalImageInfo(bytes);
    const scale = this.originalScales(key, width, height).needed;
    const bitmap = await createImageBitmap(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mediaType }), scale < 1 ? { resizeWidth: Math.max(1, Math.round(width * scale)), resizeHeight: Math.max(1, Math.round(height * scale)), resizeQuality: "high" } : {});
    return { bitmap, width, height, scale };
  }

  private settleOriginal(key: string, controller: AbortController, decoded: CanvasOriginalBitmap | null): void {
    if (this.originalImages.get(key) !== controller) {
      decoded?.bitmap.close();
      return;
    }
    this.originalImages.delete(key);
    if (decoded && this.originalPort?.isCurrent()) {
      this.originalBitmaps.get(key)?.bitmap.close();
      this.originalBitmaps.set(key, decoded);
      this.revision++;
      if (this.canvas) this.frame.request();
    } else {
      decoded?.bitmap.close();
      this.failedOriginals.add(key);
    }
    this.startOriginalReads();
  }'''),
('''    const rasters = this.readRasterSourcesJson?.();
    const frame = [this.revision, deviceWidth, deviceHeight, logicalWidth, logicalHeight, dpr, this.camera.x, this.camera.y, zoom, surface.clear, surface.grid, ghostColor].join("|");''','''    const rasters = this.readRasterSourcesJson?.();
    const emptyLabel = this.readEmptyLabel();
    const frame = [this.revision, deviceWidth, deviceHeight, logicalWidth, logicalHeight, dpr, this.camera.x, this.camera.y, zoom, surface.clear, surface.grid, ghostColor, emptyLabel].join("|");'''),
('''    const records = this.parseLayers();
    const rasterSources = this.rasterSources();
    const meta = records.find((record) => record.role === "meta");''','''    const { meta, layers, touchHandles, originals } = this.digest();
    const rasterSources = this.rasterSources();'''),
('''    this.touchHandles = records.flatMap((record) => record.role === "meta" ? record.touchHandles ?? [] : []);
    const layers = records.filter((record) => record.role !== "meta");
    this.syncOriginals(layers);''','''    this.touchHandles = touchHandles;
    this.syncOriginals(originals);'''),
('''    const shown = logicalWidth > 0 && logicalHeight > 0 ? (layer: CanvasLayerRecord) => this.extents.visible(ctx, layer, view) : undefined;''','''    const shown = logicalWidth > 0 && logicalHeight > 0 ? this.extents.shown(ctx, layers, view) : undefined;'''),
('''        const image = this.imageCache.get(this.originalKey(layer.documentOriginal));
        if (isDecodedImage(image)) ctx.drawImage(image, layer.x ?? 0, layer.y ?? 0, layer.width ?? image.naturalWidth, layer.height ?? image.naturalHeight);''','''        const held = this.originalBitmaps.get(this.originalKey(layer.documentOriginal));
        if (held) ctx.drawImage(held.bitmap, layer.x ?? 0, layer.y ?? 0, layer.width ?? held.width, layer.height ?? held.height);'''),
('''      ctx.fillText("Empty canvas", -36, 0);''','''      ctx.textAlign = "center";
      ctx.fillText(emptyLabel, 0, 0);'''),
])

edit(C+"/🎨️paint/🟦️.ts",[
('''/** 🧩️ Paints isolated group and leaf scopes with viewport-aligned reusable surfaces. */
export function paintCompositedLayers<T extends CanvasSceneNode>(root:CanvasRenderingContext2D,layers:readonly T[],paint:(ctx:CanvasRenderingContext2D,layer:T,index:number)=>void,allocate:(depth:number,width:number,height:number)=>CanvasRenderingContext2D,shown:(layer:T)=>boolean=()=>true):void {
  let previous:readonly CanvasCompositingGroup[]=[];
  const opened=new Set<string>();
  const commonDepth=(a:readonly CanvasCompositingGroup[],b:readonly CanvasCompositingGroup[])=>{
    let depth=0;
    while(depth<a.length && depth<b.length && a[depth]!.id===b[depth]!.id && a[depth]!.opacity===b[depth]!.opacity && a[depth]!.blendMode===b[depth]!.blendMode) depth++;
    return depth;
  };
  for(const layer of layers) {''','''/** 🪆️ How many enclosing groups two layers share. */
function commonDepth(a:readonly CanvasCompositingGroup[],b:readonly CanvasCompositingGroup[]):number {
  let depth=0;
  while(depth<a.length && depth<b.length && a[depth]!.id===b[depth]!.id && a[depth]!.opacity===b[depth]!.opacity && a[depth]!.blendMode===b[depth]!.blendMode) depth++;
  return depth;
}

/** 🛂️ Layer lists whose compositing hierarchy passed admission; a parsed scene is immutable, so one walk per list suffices. */
const admittedHierarchies=new WeakSet<readonly CanvasSceneNode[]>();

function admitHierarchy(layers:readonly CanvasSceneNode[]):void {
  if(admittedHierarchies.has(layers)) return;
  let previous:readonly CanvasCompositingGroup[]=[];
  const opened=new Set<string>();
  for(const layer of layers) {'''),
('''    previous=groups;
  }
  const camera=root.getTransform(),width=root.canvas.width,height=root.canvas.height;''','''    previous=groups;
  }
  admittedHierarchies.add(layers);
}

/** 🧩️ Paints isolated group and leaf scopes with viewport-aligned reusable surfaces; `shown` names, in paint order, the layers that can reach the viewport. */
export function paintCompositedLayers<T extends CanvasSceneNode>(root:CanvasRenderingContext2D,layers:readonly T[],paint:(ctx:CanvasRenderingContext2D,layer:T,index:number)=>void,allocate:(depth:number,width:number,height:number)=>CanvasRenderingContext2D,shown:Iterable<number>=layers.keys()):void {
  admitHierarchy(layers);
  const camera=root.getTransform(),width=root.canvas.width,height=root.canvas.height;'''),
('''  previous=[];
  for(const [index,layer] of layers.entries()) {
    if(layer.visible===false || !shown(layer)) continue;''','''  let previous:readonly CanvasCompositingGroup[]=[];
  for(const index of shown) {
    const layer=layers[index]!;
    if(layer.visible===false) continue;'''),
])

edit(C+"/🔲️layer-extent/🟦️.ts",[
('''/** 👁️ Answers per layer whether it can paint inside the viewport; extents are computed once per layer record. */
export function createLayerExtents(): { visible(ctx: CanvasRenderingContext2D, layer: CanvasLayerRecord, view: CanvasViewport): boolean; forget(): void } {
  let cache = new WeakMap<CanvasLayerRecord, Extent>();
  return {
    visible(ctx, layer, view) {''','''/** 🌲️ A run of consecutive layers and the bound of what they can paint together: a world box (`null` when nothing bounds it) grown by screen pixels. */
type Node = { readonly world: Box | null; readonly screen: number; readonly from: number; readonly to: number; readonly children: readonly Node[] };

/** 🪢️ Layers per leaf and nodes per branch of the paint-order tree. */
const FANOUT = 16;

const union = (a: Box, b: Box): Box => [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[2], b[2]), Math.max(a[3], b[3])];
const NOTHING: Box = [Infinity, Infinity, -Infinity, -Infinity];

function joined(items: readonly { readonly world: Box | null; readonly screen: number }[]): { world: Box | null; screen: number } {
  return items.reduce<{ world: Box | null; screen: number }>((all, item) => ({ world: all.world && item.world ? union(all.world, item.world) : null, screen: Math.max(all.screen, item.screen) }), { world: NOTHING, screen: 0 });
}

/** 👁️ Answers which layers can paint inside the viewport; extents are computed once per layer record and the tree over them once per layer list, so a camera move visits what it shows. */
export function createLayerExtents(): { visible(ctx: CanvasRenderingContext2D, layer: CanvasLayerRecord, view: CanvasViewport): boolean; shown(ctx: CanvasRenderingContext2D, layers: readonly CanvasLayerRecord[], view: CanvasViewport): number[]; forget(): void } {
  let cache = new WeakMap<CanvasLayerRecord, Extent>();
  let trees = new WeakMap<readonly CanvasLayerRecord[], Node>();
  const extentFor = (ctx: CanvasRenderingContext2D, layer: CanvasLayerRecord): { readonly extent: Extent; readonly measured: boolean } => {
    const held = cache.get(layer);
    if (held) return { extent: held, measured: true };
    let measured = true;
    const extent = extentOf(layer, (text, font) => {
      const box = measureWith(ctx, text, font);
      measured &&= box !== null;
      return box;
    });
    if (measured) cache.set(layer, extent);
    return { extent, measured };
  };
  const onScreen = (world: Box, view: CanvasViewport): Box => [world[0] * view.zoom + view.x, world[1] * view.zoom + view.y, world[2] * view.zoom + view.x, world[3] * view.zoom + view.y];
  const tree = (ctx: CanvasRenderingContext2D, layers: readonly CanvasLayerRecord[]): Node => {
    const held = trees.get(layers);
    if (held) return held;
    let settled = true;
    const bounds = layers.map((layer) => {
      const { extent, measured } = extentFor(ctx, layer);
      settled &&= measured;
      return measured && extent.parts ? joined(extent.parts.map((part) => ({ world: part.world, screen: Math.max(...part.screen) }))) : { world: null, screen: 0 };
    });
    let level: Node[] = [];
    for (let from = 0; from < bounds.length; from += FANOUT) level.push({ ...joined(bounds.slice(from, from + FANOUT)), from, to: Math.min(bounds.length, from + FANOUT), children: [] });
    while (level.length > 1) {
      const above: Node[] = [];
      for (let first = 0; first < level.length; first += FANOUT) {
        const children = level.slice(first, first + FANOUT);
        above.push({ ...joined(children), from: children[0]!.from, to: children[children.length - 1]!.to, children });
      }
      level = above;
    }
    const root = level[0] ?? { world: NOTHING, screen: 0, from: 0, to: 0, children: [] };
    if (settled) trees.set(layers, root);
    return root;
  };
  const extents = {
    visible(ctx: CanvasRenderingContext2D, layer: CanvasLayerRecord, view: CanvasViewport): boolean {'''),
('''      let extent = cache.get(layer);
      if (!extent) {
        let measured = true;
        extent = extentOf(layer, (text, font) => {
          const box = measureWith(ctx, text, font);
          measured &&= box !== null;
          return box;
        });
        if (measured) cache.set(layer, extent);
      }
      const onScreen = (world: Box): Box => [world[0] * view.zoom + view.x, world[1] * view.zoom + view.y, world[2] * view.zoom + view.x, world[3] * view.zoom + view.y];
''','''      const { extent } = extentFor(ctx, layer);
'''),
('''      if (extent.clip) open = overlap(open, grown(onScreen(extent.clip), uniform(BLEED_PX)));''','''      if (extent.clip) open = overlap(open, grown(onScreen(extent.clip, view), uniform(BLEED_PX)));'''),
('''      return extent.parts ? extent.parts.some((part) => shows(grown(grown(onScreen(part.world), part.screen), uniform(BLEED_PX)))) : shows(open);
    },
    forget() {
      cache = new WeakMap();
    },
  };
}''','''      return extent.parts ? extent.parts.some((part) => shows(grown(grown(onScreen(part.world, view), part.screen), uniform(BLEED_PX)))) : shows(open);
    },
    shown(ctx: CanvasRenderingContext2D, layers: readonly CanvasLayerRecord[], view: CanvasViewport): number[] {
      const found: number[] = [];
      const visit = (node: Node): void => {
        if (node.world) {
          const [left, top, right, bottom] = grown(onScreen(node.world, view), uniform(node.screen + BLEED_PX));
          if (!(left <= view.width && right >= 0 && top <= view.height && bottom >= 0)) return;
        }
        if (node.children.length) return node.children.forEach(visit);
        for (let index = node.from; index < node.to; index++) if (extents.visible(ctx, layers[index]!, view)) found.push(index);
      };
      visit(tree(ctx, layers));
      return found;
    },
    forget() {
      cache = new WeakMap();
      trees = new WeakMap();
    },
  };
  return extents;
}'''),
])

edit(C+"/🔶️scene/🟦️.tsx",[
('''  const emptySceneLabel = useLabel("ui.host.emptyScene");
''','''  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const emptyCanvasLabel = useLabel("ui.host.emptyCanvas");
  const emptyCanvasLabelRef = useRef(emptyCanvasLabel);
  emptyCanvasLabelRef.current = emptyCanvasLabel;
'''),
('''        originalPort,
      );
''','''        originalPort,
        () => emptyCanvasLabelRef.current,
      );
'''),
('''  }, [scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]);''','''  }, [scene?.layersJson, scene?.rasterSourcesJson, scene?.framing, emptyCanvasLabel]);'''),
])
edit(C+"/🟦️.tsx",[
('''  const textEdit = canvasTextEdit(readScene(scene?.layersJson));''','''  const textEdit = useMemo(() => canvasTextEdit(readScene(scene?.layersJson)), [readScene, scene?.layersJson]);'''),
('''import { Surface } from "@semio-tech/ui-react";''','''import { useMemo } from "./⚛️react-port-placeholder";
import { Surface } from "@semio-tech/ui-react";'''),
])
p=os.path.join(base,"copy",C+"/🟦️.tsx"); s=open(p).read().replace('import { useMemo } from "./⚛️react-port-placeholder";','import { useMemo } from "../⚛️react-port/🟦️.ts";'); open(p,"w").write(s)

U="🧰️framework/🔨️modules/🖱️ui"
edit(U+"/🌐️i18n/🧩️content-hosts/🟦️.ts",[
('''    emptyScene: { label: { normal: "Keine Szene", beginner: "Keine Szene" } },
''','''    emptyScene: { label: { normal: "Keine Szene", beginner: "Keine Szene" } },
    emptyCanvas: { label: { normal: "Leere Zeichenfläche", beginner: "Hier ist noch nichts gezeichnet" } },
'''),
('''    emptyScene: { label: { normal: "No scene", beginner: "No scene" } },
''','''    emptyScene: { label: { normal: "No scene", beginner: "No scene" } },
    emptyCanvas: { label: { normal: "Empty canvas", beginner: "Nothing is drawn here yet" } },
'''),
])
edit(U+"/🧱️elements/📚️I18n/🟦️.tsx",[
('''      readonly emptyScene: UiLabelValue;
''','''      readonly emptyScene: UiLabelValue;
      readonly emptyCanvas: UiLabelValue;
'''),
])

T=C+"/🧪️tests/🖼️original-cap/🟦️.ts"
save(T); p=os.path.join(base,"copy",T); s=open(p).read()
s=s.replace('''vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test");
  const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});''','''vi.stubGlobal("createImageBitmap", async () => ({ close() {} }));''')
s=s.replace('''vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});''','''vi.stubGlobal("createImageBitmap", async () => ({ close() {} }));''')
s=s.replace("create.mockRestore(); revoke.mockRestore(); ","").replace("originalCacheKeys","originalBitmaps")
open(p,"w").write(s)

T="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🧪️tests/🖼️original-port/🟦️.tsx"
edit(T,[
('''  const created = vi.fn(() => "blob:original"), revoked = vi.fn();
  URL.createObjectURL = created; URL.revokeObjectURL = revoked;''','''  class DecodedBitmap { close() {} }
  const decode = vi.fn(async () => new DecodedBitmap());
  vi.stubGlobal("createImageBitmap", decode);'''),
('''    const painted = (src: string) => drawn.filter(([image]) => image instanceof DecodedImage && image.src.startsWith(src));''','''    const painted = (src: string) => drawn.filter(([image]) => image instanceof DecodedImage && image.src.startsWith(src));
    const originals = () => drawn.filter(([image]) => image instanceof DecodedBitmap);'''),
('''      expect(painted("blob:")).toEqual([]);''','''      expect(originals()).toEqual([]);'''),
('''    await act(async () => { await vi.waitFor(() => expect(painted("blob:").length).toBeGreaterThan(0)); });
    const [, x, y, width, height] = painted("blob:")[0]!;''','''    await act(async () => { await vi.waitFor(() => expect(originals().length).toBeGreaterThan(0)); });
    const [, x, y, width, height] = originals()[0]!;'''),
('''    expect(revoked).toHaveBeenCalledWith("blob:original");''','''    expect(decode).toHaveBeenCalledTimes(1);'''),
])
