import json, sys

def calls(attempts, failures):
    count = int(attempts) if attempts.isdigit() else 1
    made = min(count, failures + 1)
    return made, 0 if failures < count else 7

for row in json.load(open(sys.argv[1]))["cases"]:
    made, status = calls(row["attempts"], row["failures"])
    print(json.dumps([row["name"], made, status]))
