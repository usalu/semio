import json, sys

with open(sys.argv[1], encoding="utf8") as handle:
    fixture = json.load(handle)

budget = fixture["budgetMilliseconds"]
print(json.dumps({row["id"]: "completes" if row["executionMilliseconds"] < budget else "expires" for row in fixture["cases"]}))
