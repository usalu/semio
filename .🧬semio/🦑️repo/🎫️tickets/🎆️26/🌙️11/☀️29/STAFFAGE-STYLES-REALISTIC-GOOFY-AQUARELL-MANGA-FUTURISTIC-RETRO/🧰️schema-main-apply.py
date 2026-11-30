"""Idempotent edit of the main staffage schema: swatch on every Shape variant, StyleId def, ManifestEntry.styles."""
import json, pathlib, sys
S = pathlib.Path(sys.argv[1])
path = S / "🧬️schema" / "🔣️.json"
text = path.read_text(encoding="utf8")
hatch = '            "hatch": {\n              "$ref": "#/$defs/Slug"\n            },\n'
swatch = '            "swatch": {\n              "description": "The swatch of the style palette that paints the shape; required in a rendition of a style, forbidden in the representations of an asset (validator `style-swatch-forbidden`).",\n              "$ref": "#/$defs/Slug"\n            },\n'
if '"swatch"' not in text:
    assert text.count(hatch) == 8, text.count(hatch)
    text = text.replace(hatch, hatch + swatch)
if '"StyleId"' not in text:
    anchor = '    "Reference": {'
    ids = ["realistic", "goofy", "aquarell", "manga", "futuristic", "retro"]
    block = '    "StyleId": {\n      "description": "A depiction style: realistic is the asset itself, every other style is a handcrafted rendition on the rig of the asset.",\n      "enum": [\n' + ",\n".join(f'        "{i}"' for i in ids) + '\n      ]\n    },\n'
    assert text.count(anchor) == 1
    text = text.replace(anchor, block + anchor)
    req = '        "distinction",\n        "completion"\n      ],\n      "properties": {\n        "id": {\n          "$ref": "#/$defs/Slug"\n        },\n        "category": {\n          "$ref": "#/$defs/CategoryId"\n        },'
    assert text.count(req) == 1
    text = text.replace(req, req.replace('"completion"\n', '"completion",\n        "styles"\n').replace('        "category": {\n          "$ref": "#/$defs/CategoryId"\n        },', '        "category": {\n          "$ref": "#/$defs/CategoryId"\n        },\n        "styles": {\n          "description": "The styles the asset is offered in: always contains realistic (the asset itself) plus every style with a rendition file under the asset folder (validator `manifest-styles-mismatch`).",\n          "type": "array",\n          "uniqueItems": true,\n          "minItems": 1,\n          "items": {\n            "$ref": "#/$defs/StyleId"\n          }\n        },'))
json.loads(text)
path.write_text(text, encoding="utf8")
