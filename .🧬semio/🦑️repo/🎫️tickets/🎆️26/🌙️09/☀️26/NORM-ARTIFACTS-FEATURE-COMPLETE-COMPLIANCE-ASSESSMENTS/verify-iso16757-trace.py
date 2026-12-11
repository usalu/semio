#!/usr/bin/env python3
"""🧭 Verify or regenerate only the ISO 16757 spec-trace Rust twin."""

import importlib.util
import json
import pathlib
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generator = root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py"
spec = importlib.util.spec_from_file_location("spec_trace_codegen", generator)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
directory = pathlib.Path(module.trace_dir("iso16757"))
doc = json.loads((directory / "🔣️.json").read_text())
assert [item["id"] for item in doc["items"]] == doc["specIds"]
module.trace_sections(doc)
items = {item["id"]: item for item in doc["items"]}
assert items["ISO-09"]["realisation"]["kind"] == "not-modelled"
assert items["ISO-13"]["realisation"] == {"kind": "check", "checks": ["iso16757.5.geometry.occurrences."]}
sources = module.files("iso16757")
for item in doc["items"]:
    assert item["description"]["en"] != item["description"]["de"]
    realisation = item["realisation"]
    if realisation["kind"] == "check":
        for check in realisation["checks"]:
            assert module.emitted("iso16757", check, "\n".join(sources), sources), (item["id"], check)
    if realisation["kind"] == "not-modelled":
        assert all(len(realisation["reason"][language].strip()) >= 20 for language in ("en", "de"))
        assert realisation["reason"]["en"] != realisation["reason"]["de"]
expected = module.render_rust(doc)
twin = directory / "🦀️.rs"
if "--write" in sys.argv:
    twin.write_text(expected)
assert twin.read_text() == expected
try:
    import jsonschema
except ImportError:
    print("ISO trace and Rust twin agree; JSON Schema validation unavailable (jsonschema not installed)")
else:
    problems = module.verify("iso16757", doc)
    assert not problems, problems
    print("ISO trace, JSON Schema and Rust twin agree")
