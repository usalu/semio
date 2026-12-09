"""🐍️ Independent oracle of the fleet circuit: reads the fixture and prints, per case, the open flag after each answer. A latched counter of consecutive infrastructure refusals; verdicts and every other real answer reset it, cancelled/circuit-open/disabled answers are ignored. stdlib only."""
import json,sys
fixture=json.load(open(sys.argv[1],encoding="utf8"))
alphabet=fixture["alphabet"]
out=[]
for case in fixture["cases"]:
    run=0;tripped=False;flags=[]
    for letter in case["answers"]:
        reason=alphabet[letter]
        if not tripped and reason not in("cancelled","circuit-open","disabled"):
            run=run+1 if reason=="infrastructure" else 0
            tripped=run>=case["limit"]
        flags.append(tripped)
    out.append(flags)
print(json.dumps(out))
