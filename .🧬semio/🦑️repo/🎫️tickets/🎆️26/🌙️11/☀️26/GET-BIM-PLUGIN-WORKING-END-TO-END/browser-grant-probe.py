"""🎟️ Observe an inherited normal capacity grant without starting a publisher."""
import json
import os
import subprocess

status = json.loads(subprocess.check_output(["repo","capacity","status","--json"],timeout=20))
identifier = os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
found = [grant for grant in status.get("grants",[]) if identifier and grant.get("id") == identifier]
print(json.dumps({"matchingGrants":len(found), "reservedMegabytes":found[0]["reservedMegabytes"] if len(found)==1 else None}))
