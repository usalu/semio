"""🐍️ Independent Python oracle of the host commitment refusal of the readiness loop: reads `hostRoomPattern` from the schema and prints, as JSON, the reason and the measured megabytes of the refusal in the line given as the argument, or null."""
import json,os,re,sys

HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json")))["definitions"]["Policy"]["const"]
found=re.search(POLICY["hostRoomPattern"],sys.argv[1])
print(json.dumps(None if found is None else {"reason":found.group(1),"availableMegabytes":int(found.group(2))//1048576,"floorMegabytes":int(found.group(3))//1048576,"heldMegabytes":int(found.group(4))//1048576}))
