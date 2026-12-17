"""🔎 Verify the native graph stream and its admitted route against Python and SQLite."""
from argparse import ArgumentParser
import io
import json
import sqlite3
from pathlib import Path
import subprocess
import sys

parser = ArgumentParser()
parser.add_argument("release", type=Path)
parser.add_argument("producer", type=Path)
parser.add_argument("rustc", type=Path)
parser.add_argument("sdk", type=Path)
options = parser.parse_args()
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime").resolve()
fixture = json.loads((source / "🧪️tests/graph-output.json").read_bytes())
modules = source.parents[2]
worker = modules / "📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json"
ingress = json.loads(worker.read_bytes())["definitions"]["Ingress"]["const"]
mcp = json.loads((modules / "🔌️mcp/🖼️assets/🏗️build-surface.json").read_bytes())
graph_tool, = (tool for tool in mcp["tools"] if tool["operation"] == "graph")
assert graph_tool["bind"]["--json"] is True and graph_tool["defaults"]["--graph-policy"] == "current"

class Closed(io.StringIO):
    def write(self, text):
        raise BrokenPipeError

for case in fixture["cases"]:
    sink = Closed() if case["fail"] else io.StringIO()
    try:
        json.dump(fixture["graph"], sink, ensure_ascii=False, indent=2)
        sink.write("\n")
        assert sink.getvalue() == fixture["text"]
        code = 0
    except BrokenPipeError:
        code = 1
    with sqlite3.connect(":memory:") as database:
        verdict, valid = database.execute(
            "SELECT CASE WHEN ? THEN 130 WHEN ? THEN 1 ELSE 0 END, json_valid(?)",
            (case["cancel"], case["fail"], fixture["text"]),
        ).fetchone()
    assert valid == 1 and (130 if case["cancel"] else code) == verdict == case["code"], case["name"]
for request in fixture["requests"]:
    args = request["args"]
    environment = request.get("environment", {})
    with sqlite3.connect(":memory:") as database:
        admitted, = database.execute("""
            WITH words AS (SELECT value AS word, lead(value) OVER (ORDER BY key) AS tail FROM json_each(?1)),
            policy AS (SELECT CASE word WHEN '--graph-policy' THEN tail ELSE substr(word,instr(word,'=')+1) END AS value
                       FROM words WHERE word='--graph-policy' OR word LIKE '--graph-policy=%'),
            tool AS (SELECT CASE word WHEN '--tool' THEN tail ELSE substr(word,instr(word,'=')+1) END AS value
                     FROM words WHERE word='--tool' OR word LIKE '--tool=%')
            SELECT (SELECT count(*) FROM policy)<=1
                AND coalesce((SELECT value FROM policy),json_extract(?2,'$.SEMIO_BUILD_GRAPH_POLICY'))='fresh'
                AND NOT EXISTS (SELECT 1 FROM words WHERE word IN ('--','--file','-file') OR word LIKE '--file=%' OR word LIKE '-file=%')
                AND NOT EXISTS (SELECT 1 FROM json_each(?3) AS key JOIN json_each(?2) AS env ON env.key=key.value)
                AND coalesce(json_extract(?2,'$.SEMIO_BUILD_REUSE_GRAPH'),'false')<>'true'
                AND coalesce(json_extract(?2,'$.SEMIO_BUILD_WORKERS'),'') IN ('','on','off')
                AND NOT EXISTS (SELECT 1 FROM tool WHERE NOT EXISTS (SELECT 1 FROM json_each(?4) WHERE value=tool.value))
            """, (json.dumps(args), json.dumps(environment),
                  json.dumps(ingress["decliningEnvironment"] + ingress["inheritedCapacity"]),
                  json.dumps(ingress["backends"]))).fetchone()
    assert bool(admitted) == request["stream"], request
print(f'Python and SQLite matched {len(fixture["cases"])} terminal verdicts and {len(fixture["requests"])} route decisions', flush=True)
subprocess.run([sys.executable, Path(__file__).with_name("show-native-projection-probe.py"), options.release,
                options.producer, options.rustc, options.sdk, "--fresh-graph-output"], check=True)
