"""🍽️ Independent oracle (standard library only) of the serve marker: reads the cases on standard input and prints, for each, whether a grant may be marked serving: only a resident service that is neither lent nor serving already."""
import json,sys
print(json.dumps([g.get("operation")=="interactive-service" and "lentSinceMs" not in g and "servingSinceMs" not in g for g in (case["grant"] for case in json.load(sys.stdin)["cases"])]))
