import sys,json,re; sys.path.insert(0,'.'); from edit import edit
D="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff"
edit(D+"/🔗️.graphql",('# import RasterBlendMode from "../🔗️.graphql"\n','# import RasterBlendMode from "../🔗️.graphql"\n# import RasterCanvas from "../🔗️.graphql"\n# import RasterGuide from "../🔗️.graphql"\n'),
 ("  title: String @state(class: ARTIFACT)\n","  title: String @state(class: ARTIFACT)\n  canvas: RasterCanvas @state(class: ARTIFACT)\n  guides: [RasterGuide!] @state(class: ARTIFACT)\n"),
 ("  locked: Boolean\n","  locked: Boolean\n  clipping: Boolean\n"))
edit(D+"/🛰️.proto",("  optional bool locked = 14;\n","  optional bool locked = 14;\n  optional bool clipping = 15;\n"),
 ("message RasterDiff {\n","message RasterGuideList { repeated semio.s.raster.raster.artifact.RasterGuide rows = 1; }\nmessage RasterDiff {\n"),
 ("  repeated RasterPixelRegion pixels = 7;\n","  repeated RasterPixelRegion pixels = 7;\n  optional semio.s.raster.raster.artifact.RasterCanvas canvas = 8;\n  optional RasterGuideList guides = 9;\n"))
t=D+"/🟦️.ts"
edit(t,("  parseRasterArtifact,\n","  parseRasterArtifact,\n  parseRasterCanvas,\n  parseRasterGuide,\n  type RasterCanvas,\n  type RasterGuide,\n"),
 ("  title?: string | null;\n","  title?: string | null;\n  /** 🧱️ @state artifact */\n  canvas?: RasterCanvas;\n  /** 📏️ @state artifact */\n  guides?: RasterGuide[];\n"),
 ("  locked?: boolean;\n","  locked?: boolean;\n  clipping?: boolean;\n"),
 ('    ...(Object.hasOwn(row, "layers") ?','    ...(row["canvas"] == null ? {} : { canvas: parseRasterCanvas(row["canvas"], `${at}.canvas`) }),\n    ...(row["guides"] == null ? {} : { guides: rasterRasterDiffGuardArray(row["guides"], `${at}.guides`).map((item, index) => parseRasterGuide(item, `${at}.guides[${index}]`)) }),\n    ...(Object.hasOwn(row, "layers") ?'),
 ('    opacity: row["opacity"] == null ? undefined','    ...(row["clipping"] == null ? {} : { clipping: rasterRasterDiffGuardBoolean(row["clipping"], `${at}.clipping`) }),\n    opacity: row["opacity"] == null ? undefined'))
j=D+"/🔣️.json"
s=open(j).read()
a='    "layers": {\n      "anyOf": ['
assert s.count(a)==1
ref="https://json.schemas.assets.semio-tech.com/s/raster/raster/artifact.json#/$defs/"
add='''    "canvas": {
      "anyOf": [
        {
          "$ref": "%sRasterCanvas"
        },
        {
          "type": "null"
        }
      ],
      "x-semio-state": "artifact"
    },
    "guides": {
      "type": [
        "array",
        "null"
      ],
      "items": {
        "$ref": "%sRasterGuide"
      },
      "maxItems": 256,
      "x-semio-state": "artifact"
    },
''' % (ref,ref)
s=s.replace(a,add+a)
i=s.index('"RasterLayerPatch": {'); a='        "opacity": {\n'; k=s.index(a,i)
s=s[:k]+'        "clipping": {\n          "type": [\n            "boolean",\n            "null"\n          ]\n        },\n'+s[k:]
json.loads(s); open(j,"w").write(s)
