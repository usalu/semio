"""🧪 Verifies the Shape inspector label and locale import against the neutral contract."""
import json
from pathlib import Path
import re
import sqlite3
import tomllib

fixture = json.loads((Path(__file__).parent / "fixtures/inspector-unavailable-label.json").read_text())
editor = Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
panels = editor / "📌️panels"
manifest = tomllib.loads((panels / "📦️packages/🦀️rust/Cargo.toml").read_text())
assert "semio-ui-locale" in manifest["dependencies"]
source = (panels / "🔍️inspection/🦀️.rs").read_text()
assert re.search(r"^use semio_ui_locale::\{[^}]*\bLocale\b[^}]*\};$", source, re.M), "Locale must be imported"
rule = re.search(r'let unavailable = if locale == Locale::De \{ "([^"]+)" \} else \{ "([^"]+)" \};', source)
assert rule and f'read_only(&mut rows, "{fixture["row"]}", labels.bounds.as_str(), unavailable)' in source
with sqlite3.connect(":memory:") as sql:
    for locale, expected in fixture["labels"].items():
        label, = sql.execute("SELECT CASE WHEN ? = 'de' THEN ? ELSE ? END", (locale, *rule.groups())).fetchone()
        assert label == expected, locale
print("Shape inspector locale import and both exact labels verified")
