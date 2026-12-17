"""🫧️ Independent oracle of `🧪️tests/🫧️withheld-reclaim`: the memory a host could give out once every run of ours ended, printed as JSON `[[possible, foreign], ...]`, standard library only.
@see ./🧫️fixtures/🔣️.json"""
import json,pathlib
fixture=json.loads((pathlib.Path(__file__).parent/"🧫️fixtures"/"🔣️.json").read_text(encoding="utf-8"))
rows=[]
for case in fixture["cases"]:
    withheld=0 if case["pressure"]=="normal" or case["compressed"] is None else case["compressed"]*fixture["reclaimBasisPoints"]//10000
    drained=min(case["available"]+withheld+case["ours"],case["total"])
    possible=max(0,min(drained-case["floor"],(case["total"]-case["floor"])*fixture["budgetBasisPoints"]//10000))
    rows.append([possible,max(0,case["total"]-drained)])
print(json.dumps(rows))
