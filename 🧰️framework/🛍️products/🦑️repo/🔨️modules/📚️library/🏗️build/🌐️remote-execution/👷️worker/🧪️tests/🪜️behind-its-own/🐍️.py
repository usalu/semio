"""🪜️ The independent rule of `./🔣️.json`: lent work gets the nice value of the build class of the repository's own declaration, and a process that is already lower keeps its value."""
import json, pathlib, sys

cases = json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text("utf8"))
declared = json.loads(pathlib.Path(sys.argv[1]).read_text("utf8"))["definitions"]
nice = declared["Classes"]["const"][declared["Roles"]["const"]["build"]]["nice"]
print(json.dumps({"nice": nice, "after": [max(row["before"], nice) for row in cases["lowering"]]}))
