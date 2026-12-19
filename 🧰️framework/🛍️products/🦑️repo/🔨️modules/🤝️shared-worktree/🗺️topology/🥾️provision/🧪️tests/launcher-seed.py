"""🧮️ Oracle of the provisioning launcher seed: the launcher is built whenever it is missing, the per-user command is linked only when absent, and macOS services always run the launcher."""
import json, sys
for row in json.load(sys.stdin):
    print(json.dumps({"name": row["name"], "built": not row["launcher"], "linked": not row["command"],
                      "public": "launcher" if row["platform"] == "macos" else "command"}))
