from pathlib import Path
import difflib,sys
ticket=Path(sys.argv[1])
session=Path(sys.argv[2])
host=session.parent.parent
changes={}
def edit(path,replacements):
 old=path.read_text()
 new=changes.get(path,old)
 for before, after in replacements:
  assert new.count(before)==1,(str(path),before,new.count(before))
  new=new.replace(before,after,1)
 changes[path]=new
edit(host/"🎨️paint/🟦️.ts",[
 ('  readonly image?: { readonly src?: string;','  readonly image?: { readonly assetId?: string; readonly src?: string;'),
])
edit(host/"🔶️scene/🟦️.tsx",[
 ('        () => measureWindowChromeInsets(containerRef.current),','        () => measureWindowChromeInsets(containerRef.current),\n        () => rasterSourcesRef.current,'),
 ('  }, [scene?.layersJson, scene?.framing]);','  }, [scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]);'),
 ('  layersJsonRef.current = scene?.layersJson;','  layersJsonRef.current = scene?.layersJson;\n  const rasterSourcesRef = useRef(scene?.rasterSourcesJson);\n  rasterSourcesRef.current = scene?.rasterSourcesJson;'),
])
edit(session,[
 ('      if (layer.segments?.length || layer.text || layer.image?.src) {','      if (layer.segments?.length || layer.text || layer.image?.src || layer.image?.assetId) {'),
 ('    private readonly readInsets?: () => Canvas2dFrameInsets | undefined,','    private readonly readInsets?: () => Canvas2dFrameInsets | undefined,\n    private readonly readRasterSources?: () => string | null | undefined,'),
 ('''  private parsedLayers: { readonly json: string; readonly layers: CanvasLayerRecord[] } | null = null;''','''  private parsedLayers: { readonly json: string; readonly sourcesJson: string; readonly layers: CanvasLayerRecord[] } | null = null;
  private parsedRasterSources: { readonly json: string; readonly sources: ReadonlyMap<string, string> } | null = null;

  /** 🗺️ Resolves only asset sources carried by this scene's verified lane. */
  private rasterSources(json: string): ReadonlyMap<string, string> {
    if (this.parsedRasterSources?.json === json) return this.parsedRasterSources.sources;
    const sources = new Map<string, string>();
    try {
      const pairs: unknown = JSON.parse(json);
      if (Array.isArray(pairs)) {
        for (const pair of pairs) {
          if (!Array.isArray(pair) || pair.length !== 2 || typeof pair[0] !== "string" || typeof pair[1] !== "string" || sources.has(pair[0])) {
            sources.clear();
            break;
          }
          sources.set(pair[0], pair[1]);
        }
      }
    } catch {}
    this.parsedRasterSources = { json, sources };
    return sources;
  }'''),
 ('''    const json = this.layersJson();
    if (this.parsedLayers?.json === json) return this.parsedLayers.layers;
    let layers: CanvasLayerRecord[] = [];
    try {
      layers = JSON.parse(json) as CanvasLayerRecord[];
    } catch {}
    this.parsedLayers = { json, layers };''','''    const json = this.layersJson();
    const sourcesJson = this.readRasterSources?.() ?? "[]";
    if (this.parsedLayers?.json === json && this.parsedLayers.sourcesJson === sourcesJson) return this.parsedLayers.layers;
    let layers: CanvasLayerRecord[] = [];
    try {
      const records: unknown = JSON.parse(json);
      const sources = this.rasterSources(sourcesJson);
      if (Array.isArray(records)) layers = (records as CanvasLayerRecord[]).map((layer) => {
        const image = layer.image;
        if (!image?.assetId) return layer;
        return { ...layer, image: { ...image, src: sources.get(image.assetId) } };
      });
    } catch {}
    this.parsedLayers = { json, sourcesJson, layers };'''),
])
parts=[]
for p, new in changes.items():
 old=p.read_text()
 assert old != new and len(str(p).encode("utf-16-le"))//2 < 256,p
 parts.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(ticket/"editor-raster-source-host.patch").write_text("".join(parts))
print("staged",len(changes),"files")
