#!/usr/bin/env python3
"""🛂️ Compare staged CAD descriptor Packs and semantic JSON with tracked pairs."""
import argparse
from decimal import Decimal
import hashlib
import json
from pathlib import Path
from urllib.parse import quote, urljoin
from urllib.request import urlopen

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / '🌎️hub').is_dir() and (parent / '✏️s').is_dir())
ROUTES = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🛣️routes.json"
MODULES = ROOT / '.cache/b/p/m/browser/prototype/modules'
OWNERS = (
    ('📐️cad', '🌎️hub/🧩️compositions/📐️cad/🧩️component'),
    ('🏢️cad-extension-aec-building', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧩️component'),
    ('🔥️cad-extension-aec-building-energy', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/🧩️component'),
    ('🏟️cad-extension-aec-building-structure', '✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/🧩️component'),
    ('🔷️cad-extension-spatial-shape', '✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/🧩️component'),
)


def read_descriptor(base, modules, routes, directory, filename):
    if base is None:
        return (modules / directory / filename).read_bytes()
    role = "plugin" if directory == "📐️cad" else "extension"
    pathname = f"{routes[role]}/{directory}/{filename}"
    request = urljoin(base, quote(pathname, safe="/"))
    with urlopen(request, timeout=20) as response:
        if response.geturl() != request:
            raise OSError(f"descriptor URL redirected from {request}")
        return response.read()


def semantic_json(data):
    def typed(value):
        if isinstance(value, dict):
            return {key: typed(field) for key, field in value.items()}
        if isinstance(value, list):
            return [typed(field) for field in value]
        return type(value), value

    return typed(json.loads(data, parse_int=Decimal, parse_float=Decimal))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--modules', type=Path, default=MODULES)
    parser.add_argument("--base", help="Compare descriptors served by the verified development host")
    parser.add_argument("--plugin", action="append", choices=[directory for directory, _ in OWNERS],
                        help="Check only this module directory. May be supplied more than once.")
    args = parser.parse_args()
    routes = json.loads(ROUTES.read_text(encoding="utf-8")) if args.base else None
    selected = set(args.plugin) if args.plugin else None
    success = True
    for directory, tracked in OWNERS:
        if selected is not None and directory not in selected:
            continue
        source = ROOT / tracked
        try:
            pack_file, json_file = source / '🛂️.descriptor.semio', source / '🔣️.json'
            tracked_pack, tracked_json = pack_file.read_bytes(), json_file.read_bytes()
            staged_pack = read_descriptor(args.base, args.modules, routes, directory, pack_file.name)
            staged_json = read_descriptor(args.base, args.modules, routes, directory, json_file.name)
            pack_equal = staged_pack == tracked_pack
            json_equal = semantic_json(staged_json) == semantic_json(tracked_json)
            if (tracked_pack, tracked_json) != (pack_file.read_bytes(), json_file.read_bytes()):
                raise ValueError("committed descriptor pair changed during verification")
            digest = hashlib.sha256(staged_pack).hexdigest()
            json_digest = hashlib.sha256(staged_json).hexdigest()
            committed_json_digest = hashlib.sha256(tracked_json).hexdigest()
            print(f'{directory}: pack={"MATCH" if pack_equal else "DIFFERS"} json={"MATCH" if json_equal else "DIFFERS"} '
                  f'sha256={digest} jsonSha256={json_digest} committedJsonSha256={committed_json_digest}')
            success &= pack_equal and json_equal
        except (OSError, ValueError) as error:
            print(f'{directory}: ERROR {error}')
            success = False
    return 0 if success else 1


if __name__ == '__main__':
    raise SystemExit(main())
