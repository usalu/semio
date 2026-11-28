import shutil,os
S=os.path.dirname(os.path.abspath(__file__));B=open(S+"/STB.txt").read().strip()
W=B+"/🩺️watchdog"
def put(src,dst):
    os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(S+"/src/"+src,dst)
put("policy.json",W+"/🔣️.json");put("schema.json",W+"/🧬️schema/🔣️.json");put("watchdog.ts",W+"/🟦️.ts");put("store.ts",W+"/🗄️store/🟦️.ts");put("fleet.ts",W+"/🚢️fleet/🟦️.ts")
put("watchdog_tests.ts",W+"/🧪️tests/🟦️.ts");put("watchdog_oracle.py",W+"/🧪️tests/🐍️oracle.py")
if os.path.exists(S+"/src/cancel_law.ts"):put("cancel_law.ts",W+"/🧪️tests/⚖️cancel-first/🟦️.ts")
