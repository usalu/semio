"""🛡️ Independent model of the offload-hook permission: reads {"cases":[...]} on stdin and answers per case whether the hook may start the launcher (mode not `never`, not inside a hook, native session, launcher named `repo`, operand not a script)."""
import json
import sys

data = json.load(sys.stdin)
json.dump([row["mode"] != "never" and not row["active"] and row["session"] and row["stem"] == "repo" and not row["operand"].endswith(".ts") for row in data["cases"]], sys.stdout)
