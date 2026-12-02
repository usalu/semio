#!/usr/bin/env python3
"""🛂️ Compare staged CAD descriptor Packs and semantic JSON with tracked pairs."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / '🌎️hub').is_dir() and (parent / '✏️s').is_dir())
MODULES = ROOT / '.cache/b/p/m/browser/prototype/modules'
OWNERS = (
    ('📐️cad', '🌎️hub/🧩️compositions/📐️cad/🧩️component'),
    ('🏢️cad-extension-aec-building', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧩️component'),
    ('🔥️cad-extension-aec-building-energy', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/🧩️component'),
    ('🏟️cad-extension-aec-building-structure', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/🧩️component'),
    ('🔷️cad-extension-spatial-shape', '✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/🧩️component'),
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--modules', type=Path, default=MODULES)
    args = parser.parse_args()
    success = True
    for directory, tracked in OWNERS:
        stage, source = args.modules / directory, ROOT / tracked
        try:
            staged_pack = (stage / '🛂️.descriptor.semio').read_bytes()
            tracked_pack = (source / '🛂️.descriptor.semio').read_bytes()
            staged_json = json.loads((stage / '🔣️.json').read_text(encoding='utf-8'))
            tracked_json = json.loads((source / '🔣️.json').read_text(encoding='utf-8'))
            pack_equal, json_equal = staged_pack == tracked_pack, staged_json == tracked_json
            digest = hashlib.sha256(staged_pack).hexdigest()
            print(f'{directory}: pack={"MATCH" if pack_equal else "DIFFERS"} json={"MATCH" if json_equal else "DIFFERS"} sha256={digest}')
            success &= pack_equal and json_equal
        except (OSError, ValueError) as error:
            print(f'{directory}: ERROR {error}')
            success = False
    return 0 if success else 1


if __name__ == '__main__':
    raise SystemExit(main())
