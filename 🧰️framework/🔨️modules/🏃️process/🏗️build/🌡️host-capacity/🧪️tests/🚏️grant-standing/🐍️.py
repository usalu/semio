"""🚏️ Independent oracle (standard library and jsonschema-free) of the grant standing: reads the cases on standard input and prints the standing of each."""
import json,sys
ORDER=(("lentSinceMs","lent"),("servingSinceMs","serving"))
print(json.dumps([next((name for key,name in ORDER if key in case["grant"]),"booked") if case["held"] else "released" for case in json.load(sys.stdin)["cases"]]))
