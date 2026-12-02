"""🔷 Serialize independently drawn profiles in their bone's local coordinates."""
import json
from pathlib import Path

CATALOG = next(Path("🎓️teaching/🏛️architecture/🧍️staffage").glob("*catalog"))
TONES = {"hull": .26, "hull-deep": .14, "hull-lift": .42, "cyan": .86, "magenta": .58}

def plate(bone, name, material, swatch, profile, low, high, plane="xy"):
    return dict(id=name, bone=bone, material=material, role="body", tone=TONES[swatch], swatch=swatch, kind="extrude", plane=plane, profile=profile, **{"from": low, "to": high})

def save(slug, scale, body, notes):
    path = next(CATALOG.glob("*/" + slug + "/*styles/futuristic/*.json"))
    original = path.read_text()
    rendition = json.loads(original)["rendition"]
    value = dict(status="authored", denominator=scale, body=body, decisions={key: dict(en=en, de=de) for key,(en,de) in notes.items()})
    if rendition["volumes"].get(str(scale)) == value:
        return
    start = original.index("{", original.index('"volumes"'))
    vols, length = json.JSONDecoder().raw_decode(original[start:])
    payload = json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    if str(scale) in vols:
        value_start = original.index("{", original.index('"'+str(scale)+'"', start))
        _, n = json.JSONDecoder().raw_decode(original[value_start:])
        result = original[:value_start] + payload + original[value_start+n:]
    else:
        end = start+length-1
        result = original[:end].rstrip() + ',\n      "'+str(scale)+'": '+payload+'\n    '+original[end:]
    assert json.loads(result)["rendition"]["volumes"][str(scale)] == json.loads(payload)
    path.write_text(result)
