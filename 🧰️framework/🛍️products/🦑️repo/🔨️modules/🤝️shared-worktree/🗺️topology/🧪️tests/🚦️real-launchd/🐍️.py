"""🔮️ Independent choice of the leftover probe jobs with `re` of the standard library."""
import json,re,sys
data=json.load(open(sys.argv[1],encoding="utf8"))
labels=[line.split("\t")[-1] for line in data["listing"]]
found=[(label,re.match(r"^tech\.semio\.e27probe\.(\d+)\.",label)) for label in labels]
print(json.dumps([label for label,match in found if match and int(match[1])!=data["own"] and int(match[1]) not in data["living"]]))
