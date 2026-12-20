from pathlib import Path
import base64
import hashlib
import json
import tomllib

ticket = Path(__file__).parent
live = Path("Cargo.lock").read_bytes()
peer_row = json.loads((ticket / "🗑️generated/peer-root-lock-0.json").read_text())["result"]["rows"][0]
peer = base64.b64decode(peer_row["base64"])
assert hashlib.sha256(live).hexdigest() == "b237ec8bd3d7f01ad7988655cbd3d6cac30aae16a70a8061e7d3ac34a08a293e"
assert hashlib.sha256(peer).hexdigest() == "2fdc32bb1dd528ef268bdffca23286120a22c9e442c85ae2f464b95453c4faae"

def sections(data):
    header, *parts = data.decode().split("[[package]]\n")
    rows = [(tomllib.loads("[[package]]\n" + part)["package"][0], "[[package]]\n" + part) for part in parts]
    return header, rows

header, local = sections(live)
_, remote = sections(peer)
local_names = {row["name"] for row, _ in local if "source" not in row}
additions = [(row, text) for row, text in remote if "source" not in row and row["name"] not in local_names]
assert len(additions) == 15
remote_cli = [(row, text) for row, text in remote if row["name"] == "semio-framework-repo-cli" and "source" not in row]
assert len(remote_cli) == 1
assert sum(row["name"] == "semio-framework-repo-cli" and "source" not in row for row, _ in local) == 1
local = [(remote_cli[0] if row["name"] == "semio-framework-repo-cli" and "source" not in row else (row, text)) for row, text in local]
for addition in additions:
    position = next((index for index, (row, _) in enumerate(local) if row["name"] > addition[0]["name"]), len(local))
    local.insert(position, addition)
candidate = (header + "".join(text for _, text in local)).encode()
parsed = tomllib.loads(candidate.decode())
assert len(parsed["package"]) == len(tomllib.loads(live.decode())["package"]) + 15
external = lambda doc: {(row["name"], row["version"], row.get("source"), row.get("checksum")) for row in doc["package"] if "source" in row}
assert external(parsed) == external(tomllib.loads(live.decode()))
output = ticket / "🗑️generated/root-lock-candidate.lock"
output.write_bytes(candidate)
print("candidate", output, "sha256", hashlib.sha256(candidate).hexdigest(), "added", len(additions))
