"""🎫 Keep the precise built CLI used in the public capacity verification."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
label=sys.argv[1]
if not re.fullmatch("[a-z][a-z0-9-]{0,20}",label):
    raise ValueError("Invalid binary label")
def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source,"sha256").hexdigest()
binary=generated/"entry/debug/repo"
sha=digest(binary)
subject=generated/"cs"/(label+"-"+sha[:12])/"repo"
subject.parent.mkdir(exist_ok=True)
if not subject.exists():
    os.link(binary,subject)
if digest(subject)!=sha:
    raise RuntimeError("Built subject changed during capture")
subprocess.run([sys.executable,ticket/"qualify-native-ledger-status.py",subject],check=True)
(generated/"routes"/(label+"-actor.json")).write_text(json.dumps(dict(binary=str(subject),sha256=sha),indent=2)+"\n")
print(sha)
