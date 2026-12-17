import json,sys
schema=json.load(open(sys.argv[1]))["definitions"]["Protocol"]["const"]
print(json.dumps([{"id":row["id"],"accepted":row["caseMode"]==schema["caseMode"]} for row in json.load(open(sys.argv[2]))]))
