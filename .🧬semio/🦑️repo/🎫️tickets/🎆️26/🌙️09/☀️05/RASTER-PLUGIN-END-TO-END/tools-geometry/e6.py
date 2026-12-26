import sys,re,json;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
# graphql
edit("📸️snapshot/🔗️.graphql",
 ('# import RasterAssetEntry from "../🔗️.graphql"\n','# import RasterAssetEntry from "../🔗️.graphql"\n# import RasterCanvas from "../🔗️.graphql"\n# import RasterGuide from "../🔗️.graphql"\n'),
 ("  title: String @state(class: ARTIFACT)\n","  title: String @state(class: ARTIFACT)\n  canvas: RasterCanvas! @state(class: ARTIFACT)\n  guides: [RasterGuide!]! @state(class: ARTIFACT)\n"))
edit("🔗️.graphql",
 ("  title: String @state(class: ARTIFACT)\n","  title: String @state(class: ARTIFACT)\n  canvas: RasterCanvas! @state(class: ARTIFACT)\n  guides: [RasterGuide!]! @state(class: ARTIFACT)\n"),
 ("  locked: Boolean!\n","  locked: Boolean!\n  clipping: Boolean!\n",3),
 ("union RasterLayerNode =","type RasterCanvas {\n  x: Float!\n  y: Float!\n  width: Int!\n  height: Int!\n}\n\nenum RasterGuideAxis {\n  horizontal\n  vertical\n}\n\ntype RasterGuide {\n  axis: RasterGuideAxis!\n  position: Float!\n}\n\nunion RasterLayerNode ="))
edit("📸️snapshot/🛰️.proto",
 ("  map<string, semio.framework.schema.artifact_child.ArtifactChild> assets = 5;\n","  map<string, semio.framework.schema.artifact_child.ArtifactChild> assets = 5;\n  semio.s.raster.raster.artifact.RasterCanvas canvas = 6;\n  repeated semio.s.raster.raster.artifact.RasterGuide guides = 7;\n"))
edit("🛰️.proto",
 ("  map<string, semio.framework.schema.artifact_child.ArtifactChild> assets = 5;\n}","  map<string, semio.framework.schema.artifact_child.ArtifactChild> assets = 5;\n  RasterCanvas canvas = 6;\n  repeated RasterGuide guides = 7;\n}\n\nmessage RasterCanvas {\n  double x = 1;\n  double y = 2;\n  uint32 width = 3;\n  uint32 height = 4;\n}\n\nenum RasterGuideAxis {\n  RASTER_GUIDE_AXIS_HORIZONTAL = 0;\n  RASTER_GUIDE_AXIS_VERTICAL = 1;\n}\n\nmessage RasterGuide {\n  RasterGuideAxis axis = 1;\n  double position = 2;\n}"),
 ("  bool locked = 11;\n","  bool locked = 11;\n  bool clipping = 12;\n"),
 ("  repeated RasterLayerNode children = 8;\n  bool locked = 9;\n","  repeated RasterLayerNode children = 8;\n  bool locked = 9;\n  bool clipping = 10;\n"),
 ("  repeated RasterParamEntry params = 8;\n  bool locked = 9;\n","  repeated RasterParamEntry params = 8;\n  bool locked = 9;\n  bool clipping = 10;\n"))
# ts
edit("🟦️.ts",
 ("  title?: string;\n  layers: RasterLayerNode[];","  title?: string;\n  canvas: RasterCanvas;\n  guides?: RasterGuide[];\n  layers: RasterLayerNode[];"),
 ("  locked: boolean;\n  opacity: Binary32;","  locked: boolean;\n  clipping?: boolean;\n  opacity: Binary32;",3),
 ("export type RasterLayerNode = ","/** 🖼️ The rectangle of document space that export and composite cover. */\nexport interface RasterCanvas {\n  x: Binary64;\n  y: Binary64;\n  width: number;\n  height: number;\n}\n\nexport const RASTER_GUIDE_AXES = [\"horizontal\", \"vertical\"] as const;\nexport type RasterGuideAxis = (typeof RASTER_GUIDE_AXES)[number];\n\n/** 📐️ One guide line: a horizontal guide lies at `y = position`, a vertical one at `x = position`. */\nexport interface RasterGuide {\n  axis: RasterGuideAxis;\n  position: Binary64;\n}\n\nexport type RasterLayerNode = "),
 ('    title: row["title"] === undefined ? undefined : rasterRasterArtifactGuardString(row["title"], `${at}.title`),\n','    title: row["title"] === undefined ? undefined : rasterRasterArtifactGuardString(row["title"], `${at}.title`),\n    canvas: parseRasterCanvas(row["canvas"], `${at}.canvas`),\n    ...(row["guides"] === undefined ? {} : { guides: rasterRasterArtifactGuardArray(row["guides"], `${at}.guides`).map((item, index) => parseRasterGuide(item, `${at}.guides[${index}]`)) }),\n'),
 ('    locked: rasterRasterArtifactGuardBoolean(row["locked"], `${at}.locked`),\n','    locked: rasterRasterArtifactGuardBoolean(row["locked"], `${at}.locked`),\n    ...(row["clipping"] === undefined ? {} : { clipping: rasterRasterArtifactGuardBoolean(row["clipping"], `${at}.clipping`) }),\n'),
 ("export function parseRasterLayerNode(","export function parseRasterCanvas(value: unknown, at = \"$\"): RasterCanvas {\n  const row = rasterRasterArtifactGuardObject(value, at);\n  return {\n    x: parseBinary64(row[\"x\"]),\n    y: parseBinary64(row[\"y\"]),\n    width: rasterRasterArtifactGuardInteger(row[\"width\"], `${at}.width`, { minimum: 1, maximum: 16384 }),\n    height: rasterRasterArtifactGuardInteger(row[\"height\"], `${at}.height`, { minimum: 1, maximum: 16384 }),\n  };\n}\n\nexport function parseRasterGuide(value: unknown, at = \"$\"): RasterGuide {\n  const row = rasterRasterArtifactGuardObject(value, at);\n  return { axis: rasterRasterArtifactGuardMember(row[\"axis\"], `${at}.axis`, RASTER_GUIDE_AXES), position: parseBinary64(row[\"position\"]) };\n}\n\nexport function parseRasterLayerNode("))
edit("📸️snapshot/🟦️.ts",
 ('import { parseRasterLayerNode, type RasterLayerNode } from "../🟦️.ts";','import { parseRasterCanvas, parseRasterGuide, parseRasterLayerNode, type RasterCanvas, type RasterGuide, type RasterLayerNode } from "../🟦️.ts";'),
 ("  title?: string;\n","  title?: string;\n  /** 🖼️ @state artifact */\n  canvas: RasterCanvas;\n  /** 📐️ @state artifact */\n  guides?: RasterGuide[];\n"),
 ('    title: row["title"] === undefined ? undefined : rasterRasterSnapshotGuardString(row["title"], `${at}.title`),\n','    title: row["title"] === undefined ? undefined : rasterRasterSnapshotGuardString(row["title"], `${at}.title`),\n    canvas: parseRasterCanvas(row["canvas"], `${at}.canvas`),\n    ...(row["guides"] === undefined ? {} : { guides: rasterRasterSnapshotGuardArray(row["guides"], `${at}.guides`).map((item, index) => parseRasterGuide(item, `${at}.guides[${index}]`)) }),\n'))
# json
canvas_ref='"https://json.schemas.assets.semio-tech.com/s/raster/raster/artifact.json#/$defs/'
edit("📸️snapshot/🔣️.json",
 ('"required": ["schema", "id", "layers"]','"required": ["schema", "id", "canvas", "layers"]'),
 ('    "layers": {\n','    "canvas": { "$ref": '+canvas_ref+'RasterCanvas", "x-semio-state": "artifact" },\n    "guides": { "type": "array", "maxItems": 256, "items": { "$ref": '+canvas_ref+'RasterGuide" }, "x-semio-state": "artifact" },\n    "layers": {\n'))
s=open("🔣️.json",encoding="utf-8").read()
s2=s.replace('  "required": [\n    "schema",\n    "id",\n    "layers",','  "required": [\n    "schema",\n    "id",\n    "canvas",\n    "layers",',1); assert s2!=s; s=s2
s2=s.replace('    "layers": {\n','    "canvas": {\n      "$ref": "#/$defs/RasterCanvas",\n      "x-semio-state": "artifact"\n    },\n    "guides": {\n      "type": "array",\n      "maxItems": 256,\n      "items": {\n        "$ref": "#/$defs/RasterGuide"\n      },\n      "x-semio-state": "artifact"\n    },\n    "layers": {\n',1); assert s2!=s; s=s2
clip='''            "clipping": {
              "type": "boolean",
              "x-semio-ui": {
                "widget": "toggle",
                "role": "value",
                "label": {
                  "en": "Clipping mask",
                  "de": "Schnittmaske"
                },
                "description": {
                  "en": "Clips the layer to the layer below it.",
                  "de": "Beschneidet die Ebene auf die darunterliegende."
                },
                "group": "appearance",
                "order": 65
              }
            },
            "transform": {
              "$ref": "#/$defs/RasterTransform",'''
needle='''            "transform": {
              "$ref": "#/$defs/RasterTransform",'''
assert s.count(needle)==3; s=s.replace(needle,clip)
def ui(en,de,order,extra=""):
    return '{ "role": "value", "label": { "en": "%s", "de": "%s" }, "order": %d%s }'%(en,de,order,extra)
defs='''  "$defs": {
    "RasterCanvas": {
      "title": "RasterCanvas",
      "type": "object",
      "additionalProperties": false,
      "required": ["x", "y", "width", "height"],
      "properties": {
        "x": { "type": "number", "minimum": -1000000, "maximum": 1000000, "x-semio-ui": %s },
        "y": { "type": "number", "minimum": -1000000, "maximum": 1000000, "x-semio-ui": %s },
        "width": { "type": "integer", "minimum": 1, "maximum": 16384, "x-semio-ui": %s },
        "height": { "type": "integer", "minimum": 1, "maximum": 16384, "x-semio-ui": %s }
      },
      "x-semio-ui": { "label": { "en": "Canvas", "de": "Arbeitsfläche" } }
    },
    "RasterGuide": {
      "title": "RasterGuide",
      "type": "object",
      "additionalProperties": false,
      "required": ["axis", "position"],
      "properties": {
        "axis": { "type": "string", "enum": ["horizontal", "vertical"], "x-semio-ui": %s },
        "position": { "type": "number", "minimum": -1000000, "maximum": 1000000, "x-semio-ui": %s }
      },
      "x-semio-ui": { "label": { "en": "Guide", "de": "Hilfslinie" } }
    },
'''%(ui("Left","Links",10),ui("Top","Oben",20),ui("Width","Breite",30),ui("Height","Höhe",40),ui("Direction","Richtung",10),ui("Position","Position",20))
assert s.count('  "$defs": {\n')==1; s=s.replace('  "$defs": {\n',defs)
json.loads(s); open("🔣️.json","w",encoding="utf-8").write(s)
