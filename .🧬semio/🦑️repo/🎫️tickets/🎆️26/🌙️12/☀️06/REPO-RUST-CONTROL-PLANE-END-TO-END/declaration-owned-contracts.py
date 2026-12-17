"""🧾 Check registered unit metadata with Python's JSON and substitution libraries."""
import json
from pathlib import Path
import re
import sys

ticket = Path(__file__).parent
build = Path(sys.argv[1])
fixture = json.loads((ticket / "declaration-owned-tools.json").read_text(encoding="utf-8"))


def schema(path):
    """🔣 Read one authored document's named definitions."""
    return json.loads((build / path).read_text(encoding="utf-8"))["definitions"]


def argv(row, fields=None):
    """⌨️ Project the literal registry alias and its argument tail."""
    fields = fields or {}
    return [row["toolAlias"], *(re.sub(r"\{([^}]+)\}", lambda token: fields.get(token[1], token[0]), word) for word in row["arguments"])]


python = schema("🧩️units/🏃️exec/🔣️.json")["Python"]["const"]
tex = schema("🧩️units/📓️tex/🏃️execution/🔣️.json")["Rules"]["const"]
dotnet = schema("🧩️units/🔷️dotnet/🏃️execution/🔣️.json")["Rules"]["const"]
cargo = schema("⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json")
assert argv(python) + ["worker.py"] == fixture["argv"]["python"]
assert argv(tex, {"source": "book/main.tex"}) == fixture["argv"]["tex"]
assert argv(dotnet, {"verb": "build", "project": "App.csproj", "configuration": "Release"}) == fixture["argv"]["dotnet"]
assert cargo["Configuration"]["const"]["repoVerb"] == cargo["Policy"]["properties"]["repoVerb"]["const"] == fixture["repoVerb"]
print("Python verified three argv contracts and the Cargo Repo verb independently.")
