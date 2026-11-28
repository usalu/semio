import shutil,os
S=os.path.dirname(os.path.abspath(__file__));B=open(S+"/STB.txt").read().strip()
D=B+"/🏡️resident/🏠️machine-daemon"
def put(src,dst):
    os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(S+"/src/"+src,dst)
put("dpolicy.json",D+"/🔣️.json");put("dschema.json",D+"/🧬️schema/🔣️.json");put("daemon.ts",D+"/🟦️.ts")
put("daemon_tests.ts",D+"/🧪️tests/🟦️.ts");put("daemon_oracle.py",D+"/🧪️tests/🐍️oracle.py")
