import json
import pathlib
import re
import tomllib

fixture = json.loads(pathlib.Path(__file__).with_name("bim-hubs-import.json").read_text())
manifest = pathlib.Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️hubs/📦️packages/🦀️rust/Cargo.toml")
owner = tomllib.loads(manifest.read_text())
dependency = tomllib.loads((manifest.parent / owner["dependencies"][fixture["package"]]["path"] / "Cargo.toml").read_text())
assert dependency["package"]["name"] == fixture["package"]
assert dependency["lib"]["name"] == fixture["target"]
assert re.search(r"use\s+" + re.escape(fixture["target"] + "::" + fixture["item"]) + r"\s*;", (manifest.parent / "../../🦀️.rs").read_text())
print("BIM hubs import matches Cargo package and library target")
