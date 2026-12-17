import json, os, runpy
here = os.path.dirname(__file__)
checker = runpy.run_path(os.path.join(here, "..", "🐍️check.py"))
for case in json.load(open(os.path.join(here, "struct-default.json"), encoding="utf-8")):
    parsed, _ = checker["parse_rust_text"](case["source"])
    actual = {field.name: (field.optional or field.extra.get("container_default", False)) for field in checker["rust_fields"](parsed["Patch"], {})}
    assert actual == case["expected"], (actual, case["expected"])
print("struct default cases passed")

field = checker["Field"]
rec = checker["Rec"]
ty = checker["Ty"]("string")
for required, nullable, expect_mismatch in [(False, False, False), (True, True, True), (False, True, True), (True, False, False)]:
    json_field = field("x", ty, optional=(not required or nullable), extra={"required": required, "nullable": nullable})
    rust_field = field("x", ty, extra={"container_default": True})
    issues = []
    checker["compare_type"]("fixture", "Patch", rec("Patch", [json_field]), "rust", rec("Patch", [rust_field]), issues)
    assert any(issue[1] == "optional" for issue in issues) == expect_mismatch, issues
