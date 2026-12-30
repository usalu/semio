"""🧪 Verify committed weather vectors against the independent implementation."""
import importlib.util
import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests")
spec = importlib.util.spec_from_file_location("weather", root / "🏛️mutate-energy-model-1/🌧️portable-weather/🐍️.py")
weather = importlib.util.module_from_spec(spec)
spec.loader.exec_module(weather)
for case in ("✅️captures", "⛔️refuses"):
    base = root / "🧫️fixtures/🧬️mutations/🔋️model/🌧️set-portable-weather" / case
    def read(path):
        return json.loads((base / path / "🔣️.json").read_text())
    before, mutation = read("📸️snapshot/⬅️before"), read("🦠️mutation")
    after, diff, outcome = weather.apply(before, mutation)
    assert (after, diff, outcome) == (read("📸️snapshot/➡️after"), read("🔺️diff"), read("🎯️outcome"))
    undo = weather.inverse(before, mutation)
    if undo:
        assert weather.apply(after, undo[0])[0] == before
