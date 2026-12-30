import json
import sys
import tomllib

request = json.load(sys.stdin)
before, after = (
    tomllib.loads("\n".join(request[key]))["profile"]["dev"]
    for key in ("old", "next")
)
package = request["package"]
assert before["codegen-units"] == after["codegen-units"] == 16
assert before["lto"] == after["lto"] == "thin"
assert before["opt-level"] == after["opt-level"] == "s"
assert package not in before["package"]
assert after["package"].pop(package) == {"codegen-units": 32}
assert before == after
