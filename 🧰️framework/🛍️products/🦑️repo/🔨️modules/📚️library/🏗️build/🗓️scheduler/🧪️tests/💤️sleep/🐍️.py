"""💤️ Independent Python model (standard library only) of the sleep detector: a wake is a wall clock delta that exceeds the slowest clock delta by the drift threshold. Reads the shared scenarios on stdin, prints one verdict per case."""
import json,sys

suite=json.load(sys.stdin)
print(json.dumps([{"wake":case["wallDelta"]-min(case["sourceDeltas"])>=suite["sleepDriftMs"]} for case in suite["cases"]]))
