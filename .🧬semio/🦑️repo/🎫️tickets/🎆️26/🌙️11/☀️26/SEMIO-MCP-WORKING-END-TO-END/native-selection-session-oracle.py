import hashlib
import json
import struct
from pathlib import Path

case = json.loads(Path("🌎️hub/🚀️local-bootstrap/🎯️native-selection/🔣️.json").read_text())
session = case["envelope"]["sessionId"].encode()
user = case["session"]["userId"].encode()
wire = b"semio/hub/directory-event-page/session-binding/v1\0" + struct.pack(">I", len(session)) + session + struct.pack(">I", len(user)) + user + struct.pack(">Qq", case["session"]["authorizationGeneration"], case["session"]["expiresAt"])
assert hashlib.sha256(wire).hexdigest() == case["session"]["sessionBindingSha256"]
print("Independent session-binding SHA-256 matched")
