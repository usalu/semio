"""🚚 Move the generic mutation.* refusal notices from the FEM app tables into the framework notice table (Rust, TS twin, fixture)."""
import json, pathlib, re
R = pathlib.Path("C:/semio")
K = R / "🧰️framework/🔨️modules/🎠️kernel"
NEW = [("mutation.target-referenced", "The item is still used by other items — change or remove those first.", "Das Element wird noch von anderen Elementen verwendet — diese zuerst ändern oder entfernen."),
       ("mutation.invariant", "Nothing was changed: this edit would make the document invalid.", "Nichts wurde geändert: Diese Bearbeitung würde das Dokument ungültig machen.")]
rs = K / "📜️history/🦀️.rs"; s = rs.read_text(encoding="utf-8")
if '("mutation.invariant",' not in s:
    n = int(re.search(r"FRAMEWORK_FAULT_NOTICE_LABELS: \[\(&str, &str, &str\); (\d+)\]", s).group(1))
    s = s.replace(f"FRAMEWORK_FAULT_NOTICE_LABELS: [(&str, &str, &str); {n}]", f"FRAMEWORK_FAULT_NOTICE_LABELS: [(&str, &str, &str); {n + len(NEW)}]")
    a = s.index('    ("mutation.target-mismatch",'); b = s.index("\n", a) + 1
    s = s[:b] + "".join(f'    ("{c}", "{e}", "{d}"),\n' for c, e, d in NEW) + s[b:]
    rs.write_text(s, encoding="utf-8")
ts = K / "🏷️notice-labels/🟦️.ts"; s = ts.read_text(encoding="utf-8")
if '"mutation.invariant"' not in s:
    a = s.index('  { code: "mutation.target-mismatch"'); b = s.index("\n", a) + 1
    s = s[:b] + "".join(f'  {{ code: "{c}", en: "{e}", de: "{d}" }},\n' for c, e, d in NEW) + s[b:]
    ts.write_text(s, encoding="utf-8")
fx = K / "🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json"; s = fx.read_text(encoding="utf-8")
if '"mutation.invariant"' not in s:
    a = s.index('"code": "mutation.target-mismatch"'); b = s.index("},", a) + 2
    s = s[:b] + "".join(f'\n    {{\n      "code": "{c}",\n      "en": "{e}",\n      "de": "{d}"\n    }},' for c, e, d in NEW) + s[b:]
    json.loads(s); fx.write_text(s, encoding="utf-8")
for p in ["◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs", "🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs"]:
    f = R / "✏️s/🔌️plugins/🏗️fem/🗿️artifacts" / p; s = f.read_text(encoding="utf-8")
    s2 = re.sub(r"\n        table\.extend\(\[\n(            \(\"mutation\.[^\n]*\n)+        \]\);", "", s)
    if s2 != s: f.write_text(s2, encoding="utf-8"); print("cleaned", p)
print("ok")
