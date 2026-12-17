"""🎨 Admit immutable parsed segments to the mounted Canvas Path2D cache."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-point-drag-sparse-inverse-dec13.zip"
optin=root/"draw-react-static-path-cache-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="dba9e8afaf12f5863389ae36a9a6307772987a90c046b633ff4cceb3ccc92bfd"
assert sha256(optin.read_bytes()).hexdigest()=="d04901515581cd364e9986367917bb01c54e969efa8ed7b93d4100784b892dc6"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
guards=json.loads((root/"draw-point-drag-performance-guards-dec13.json").read_text())
manifest=json.loads((root/"editor-composed-shared-frame-parser-dec13.json").read_text())

def replace(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)

with ZipFile(optin) as archive:
    session_path,=(path for path in archive.namelist() if "📐️Canvas2dHost/🗂️layers-session/" in path)
    painter_path,=(path for path in archive.namelist() if "📐️Canvas2dHost/🎨️paint/" in path)
    session=archive.read(session_path).decode()
    painter=archive.read(painter_path)
assert sha256(session.encode()).hexdigest()=="d27875ee60a26c2cce92c68a0f904e929a903cb302be9f94a7565df316bf94fd"
assert sha256(painter).hexdigest()=="7b75f092c77c4bb04fe7bb0066a54949277d18c705e3c2954dc2b862b1560765"
assert entries[session_path].decode()==manifest[session_path.removeprefix("tree/")]["body"]
scene_path,=(path for path in entries if "📐️Canvas2dHost/🔶️scene/" in path)
scene=entries[scene_path].decode()
assert scene==manifest[scene_path.removeprefix("tree/")]["body"]

session=replace(session,'  private readonly pathCache = new WeakMap<NonNullable<CanvasLayerRecord["segments"]>, Path2D>();',
'''  private readonly pathCache = new WeakMap<NonNullable<CanvasLayerRecord["segments"]>, Path2D>();
  private readonly retainedPathSegments = new WeakSet<NonNullable<CanvasLayerRecord["segments"]>>();''')
session=replace(session,'    private readonly immutablePaths = false,','    private readonly retainCompiledPaths = false,')
marker="  /** 🐢️ The layers parsed once per"
assert session.count(marker)==1
session=session.replace(marker,'''  /** 🧊 Admits parsed paths before their segment identities can outlive a render. */
  private resolveLayer(layer: CanvasLayerRecord, sources: ReadonlyMap<string, string>): CanvasLayerRecord {
    const segments = layer.segments;
    if (this.retainCompiledPaths && Array.isArray(segments) && !this.retainedPathSegments.has(segments)) {
      for (const segment of segments) {
        if (!obj(segment)) continue;
        for (const name of ["to", "ctrl", "ctrl1", "ctrl2"]) {
          const point = segment[name];
          if (Array.isArray(point)) Object.freeze(point);
        }
        Object.freeze(segment);
      }
      Object.freeze(segments);
      this.retainedPathSegments.add(segments);
    }
    const image = layer.image;
    return image?.assetId ? { ...layer, image: { ...image, src: sources.get(image.assetId) } } : layer;
  }

'''+marker)
session=replace(session,'''        const layers = Array.from(prepared.layers(), item => {
          const layer = item as CanvasLayerRecord;
          return layer.image?.assetId ? { ...layer, image: { ...layer.image, src: sources.get(layer.image.assetId) } } : layer;
        });''','''        const layers = Array.from(prepared.layers(), item => this.resolveLayer(item as CanvasLayerRecord, sources));''')
session=replace(session,'''      if (Array.isArray(records)) layers = (records as CanvasLayerRecord[]).map((layer) => {
        const image = layer.image;
        if (!image?.assetId) return layer;
        return { ...layer, image: { ...image, src: sources.get(image.assetId) } };
      });''','''      if (Array.isArray(records)) layers = (records as CanvasLayerRecord[]).map(layer => this.resolveLayer(layer, sources));''')
session=replace(session,'drawSceneNode(ctx, layer, this.imageCache, dpr, this.immutablePaths ? this.pathCache : undefined);',
'''const segments = layer.segments;
      const pathCache = segments && this.retainedPathSegments.has(segments) ? this.pathCache : undefined;
      drawSceneNode(ctx, layer, this.imageCache, dpr, pathCache);''')
scene=replace(scene,"        frameParser,\n      );","        frameParser,\n        true,\n      );")
painter_source=painter_path.removeprefix("tree/")
assert painter_source not in stage["bases"] and painter_source not in guards
stage["bases"][painter_source]=guards[painter_source]="967d35f77a178aa45b4cc7911a94c7b1906986d5855fd629806ed715ad085cc4"
for path, candidate in ((session_path,session.encode()),(scene_path,scene.encode()),(painter_path,painter)):
    entries[path]=candidate
    manifest[path.removeprefix("tree/")]={"sha":sha256(candidate).hexdigest(),"body":candidate.decode()}

stage["id"]="draw-mounted-static-path-cache-dec13"
stage["title"]="Reuse Immutable Canvas Paths in the Mounted Renderer"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
assert len(stage["bases"])==46 and len(guards)==65
(root/"draw-mounted-static-path-cache-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
(root/"editor-composed-mounted-static-path-cache-dec13.json").write_text(json.dumps(manifest,ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"]),"guards":len(guards)}))
