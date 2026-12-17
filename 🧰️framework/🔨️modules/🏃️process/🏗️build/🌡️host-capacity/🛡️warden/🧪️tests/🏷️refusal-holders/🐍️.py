"""🐍️ Independent oracle of the refusal holder names over the same fixture: largest by megabytes, ties by command, cut and joined as the schema states."""
import json,pathlib,sys
here=pathlib.Path(__file__).parent;limits=json.loads((here/"../../../🧬️schema/🔣️.json").read_text(encoding="utf8"))["definitions"]["RefusalHolders"]["const"]
failed=0
for case in json.loads((here/"🧫️fixtures/🔣️.json").read_text(encoding="utf8"))["cases"]:
    rows=sorted(case["others"] or [],key=lambda row:(-row["megabytes"],row["command"]))[:limits["maximum"]]
    actual=", ".join(f'{row["command"][:limits["commandCharacters"]]} {row["megabytes"]} MB' for row in rows)
    failed+=actual!=case["expected"];print(("ok " if actual==case["expected"] else "FAIL ")+case["id"])
sys.exit(1 if failed else 0)
