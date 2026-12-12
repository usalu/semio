"""🔎️ Check owned cancellation fixture processes without signalling them."""
import json
import os
import sys
result = {}
for raw in sys.argv[1:]:
    try:
        os.kill(int(raw), 0)
        result[raw] = "alive"
    except ProcessLookupError:
        result[raw] = "gone"
    except PermissionError:
        result[raw] = "inaccessible"
print(json.dumps(result, sort_keys=True))
