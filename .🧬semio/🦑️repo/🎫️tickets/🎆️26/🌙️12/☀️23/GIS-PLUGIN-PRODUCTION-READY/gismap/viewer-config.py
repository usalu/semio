#!/usr/bin/env python3
"""🧫️ Handcrafts the leaves, vectors, schemas and oracle records of the viewer window config."""
import hashlib, json, pathlib

ROOT = pathlib.Path(__file__).resolve().parents[8]
SURFACE = "👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config"
SUBSET = "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any"
CONFIG = ROOT / SUBSET / SURFACE
MUTATIONS = CONFIG / "🧬️schema/🧬️mutations"
FIXTURES = CONFIG / "🧪️tests/🧫️fixtures"
ID = "https://json.schemas.assets.semio-tech.com/app/gis/gismap/map-viewer-window/config"
CAPABILITY = "gis-gismap-1-any-viewer-view-map-config-mutate"
ORIGIN = {"x": 0.0, "y": 0.0, "zoom": 1.0}
MOVED = {"x": 1250.5, "y": -830.25, "zoom": 3.5}
BASE = {"camera": ORIGIN, "hiddenLayers": [], "renderMode": "combined", "vectorStyle": "colored", "lodMode": "automatic"}
CAMERA_PROPERTY = {"type": "object", "additionalProperties": False, "required": ["x", "y", "zoom"], "properties": {"x": {"type": "number"}, "y": {"type": "number"}, "zoom": {"type": "number", "exclusiveMinimum": 0}}}
STRING = {"type": "string"}
KINDS = [
    ("set-camera", "🎥️set-camera", "SetCamera", "🎥️", "Set Camera", {"camera": MOVED}, {"camera": MOVED}, {"camera": CAMERA_PROPERTY}),
    ("set-layer-visibility", "👁️set-layer-visibility", "SetLayerVisibility", "👁️", "Set Layer Visibility", {"layerId": "roads", "visible": False}, {"hiddenLayers": ["roads"]}, {"layerId": STRING, "visible": {"type": "boolean"}}),
    ("set-render-mode", "🖼️set-render-mode", "SetRenderMode", "🖼️", "Set Render Mode", {"value": "vector"}, {"renderMode": "vector"}, {"value": {"type": "string", "enum": ["image", "vector", "combined"]}}),
    ("set-vector-style", "🎨️set-vector-style", "SetVectorStyle", "🎨️", "Set Vector Style", {"value": "figureGround"}, {"vectorStyle": "figureGround"}, {"value": {"type": "string", "enum": ["colored", "figureGround", "invertedFigure"]}}),
    ("set-lod-mode", "🔽️set-lod-mode", "SetLodMode", "🔽️", "Set Lod Mode", {"value": "city"}, {"lodMode": "city"}, {"value": STRING}),
]


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def record(path, role):
    data = path.read_bytes()
    return {"role": role, "path": "../" + path.relative_to(CONFIG).as_posix(), "mediaType": "application/json", "sha256": "sha256:" + hashlib.sha256(data).hexdigest(), "bytes": len(data)}


evidence = []
for tag, (kind, folder, variant, emoji, name, payload, change, properties) in enumerate(KINDS):
    leaf = MUTATIONS / folder
    write(leaf / "🔣️.json", {"schemaVersion": 1, "owner": f"{SUBSET}/{SURFACE}/🧬️schema/🧬️mutations/{folder}", "semanticKind": kind, "displayName": name, "emoji": emoji, "aggregateVariant": variant, "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": kind, "binaryTag": tag, "invertibility": "explicit-mutation", "diffParticipation": "apply-only", "outcomeClasses": ["applied", "no-op"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "text", "binary", "json-schema"]})
    write(leaf / "🧬️schema/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"{ID}/mutation/{kind}/schema.json", "title": variant, "type": "object", "additionalProperties": False, "required": ["kind", *properties], "properties": {"kind": {"const": kind}, **properties}})
    after = {**BASE, **change}
    for outcome, directory, before, diff, status in [("applied", "✅️ok", BASE, change, {"status": "applied", "messages": []}), ("no-op", "🟰️nop", after, {}, {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]})]:
        vector = FIXTURES / folder / directory
        files = [("expected-before", vector / "📸️snapshot/⬅️before/🔣️.json", before), ("mutation", vector / "🦠️mutation/🔣️.json", {"kind": kind, **payload}), ("expected-after", vector / "📸️snapshot/➡️after/🔣️.json", after), ("expected-diff", vector / "🔺️diff/🔣️.json", diff), ("declared-outcome", vector / "🎯️outcome/🔣️.json", status)]
        for _, path, value in files:
            write(path, value)
        evidence.append({"id": f"{kind}-{outcome}", "class": "handcrafted", "target": {"artifact": "s.gis.gismap", "standard": "1", "subset": "any", "surface": SURFACE}, "mutation": kind, "outcome": outcome, "units": {"length": "unitless", "angle": "unitless"}, "files": [record(path, role) for role, path, _ in files], "provenance": {"source": "authored", "license": "public-domain (handcrafted by this repository)", "attribution": "Handcrafted before/mutation/after vector authored against this state lane's own schema.", "security": "scanned-clean", "privacy": "no-personal-data"}, "comparisonProfile": "ordered-json-v1", "reproducible": True, "family": "config-state-lane", "notes": f"{name} {'changes exactly its own field' if outcome == 'applied' else 'is a warned no-op when the window already holds the value'}."})

write(MUTATIONS / "🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"{ID}/mutations.json", "title": "GisMapViewerWindowConfigMutation", "oneOf": [{"$ref": f"{ID}/mutation/{kind[0]}/schema.json"} for kind in KINDS]})
write(CONFIG / "🧬️schema/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"{ID}/schema.json", "title": "GisMapViewerWindowConfig", "type": "object", "additionalProperties": False, "required": list(BASE), "properties": {"camera": {**CAMERA_PROPERTY, "x-semio-state": "config", "x-semio-owner": "window"}, **{key: {**value, "x-semio-state": "config", "x-semio-owner": "window"} for key, value in [("hiddenLayers", {"type": "array", "items": STRING, "uniqueItems": True}), ("renderMode", KINDS[2][7]["value"]), ("vectorStyle", KINDS[3][7]["value"]), ("lodMode", STRING)]}}})

oracles_path = CONFIG / "🔮️oracles/🔣️.json"
oracles = json.loads(oracles_path.read_text(encoding="utf-8"))
kinds = [kind[0] for kind in KINDS]
decision = oracles["noOracleDecisions"][0]
decision["rationale"] = decision["rationale"].replace("camera (x, y, zoom)", "camera, hidden layers, render mode, vector style and level of detail").replace("each kind (`set-camera`)", "each kind (" + ", ".join(f"`{kind}`" for kind in kinds) + ")")
oracles["mutationCatalogs"][0]["kinds"] = kinds
oracles["mutationManifests"][0]["mutations"] = [{"id": kind[0], "capability": CAPABILITY, "payloadSchema": "🧬️schema/🔣️.json", "outcomes": ["applied", "no-op"], "productionDispatch": {"operation": kind[0], "bridgeVersion": 1, "variant": kind[2]}, "oracleRequirements": [{"capability": CAPABILITY, "qualifyingKind": "third-party-library"}]} for kind in KINDS]
oracles["testEvidence"] = evidence
write(oracles_path, oracles)
