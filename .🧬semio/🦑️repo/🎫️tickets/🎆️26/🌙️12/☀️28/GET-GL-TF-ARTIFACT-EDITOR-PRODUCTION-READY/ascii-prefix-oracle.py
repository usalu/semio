import json, sys
law=json.load(open(sys.argv[1]))
for case in law["cases"]:
    data=bytes(case["bytes"])
    try: data.decode("ascii"); accepted=len(data); stopped=False
    except UnicodeDecodeError as error: accepted=error.start; stopped=True
    assert (accepted,stopped)==(case["accepted"],case["stopped"]),case["name"]
overdraft=law["overdraft"]
assert overdraft["underLoan"] < overdraft["lookupWork"] + 2 == overdraft["exactLoan"]
assert bytes(overdraft["bytes"]).decode("ascii", errors="ignore") == "a"
print("Python ASCII codec verified prefix and overdraft fixture")
