"""🔬 Check portable native tool-miss text and references against the authored catalogs."""
import hashlib
import json
from pathlib import Path
import sys

fixture, declaration, faults = (json.loads(Path(arg).read_text(encoding="utf-8")) for arg in sys.argv[1:])
entries = {entry["id"]: entry for entry in declaration["tools"]}
for row in fixture["diagnostics"]:
    entry = entries[row["tool"]]
    platform, language = row["platform"], row["language"]
    hint = entry["provision"].get("hints", {}).get(platform, entry["provision"]["command"])
    attempts = {
        "environment": lambda locator: locator["name"],
        "path": lambda _: "PATH " + entry["commands"][0],
    }
    tried = [attempts[locator["kind"]](locator) for locator in entry["locate"]]
    assert tried == row["tried"] and hint == row["hint"], row
    message = declaration["messages"]["toolMissing"][language].format(tool=entry["id"], tried=", ".join(tried), command=hint)
    reference = hashlib.sha256(f"ToolErrorV1\n{message}".encode("utf-8")).hexdigest()[:8]
    assert faults["messages"]["error.internal"][language].format(message=message, reference=reference) == row["output"], row
for row in fixture["routes"]:
    entry = entries[row["tool"]]
    locations = {locator["kind"] for locator in entry["locate"]}
    supported = row["operand"] in {entry["id"], entry["commands"][0]} and row["platform"] in entry["platforms"]
    direct = "path" in locations and not locations.difference({"environment", "path"}) and not entry.get("invocations")
    system = entry["pin"]["state"] == entry["provision"]["kind"] == "system"
    assert (supported and direct and system) == row["eligible"], row
print(f"Verified {len(fixture['diagnostics'])} portable diagnostics and {len(fixture['routes'])} routes against authored catalogs")
