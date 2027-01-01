"""🏠️ Puts the three test files that must not reach into the home folder of the person who runs them into `a-waiting-command-waits-outside-and-asks-the-warden-stage`, its joint stage and the way back: outside/root-command.test.ts, trampoline.test.ts, door-main.test.ts over live's text. Removes nothing; run after the lay scripts. usage, from the checkout root: python3 -I put-three-tests-into-the-stage.py"""
import hashlib,json,os
H=os.path.expanduser("~/.local/share/semio/");O=os.path.join(os.path.dirname(os.path.abspath(__file__)),"outside/");B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
FILES={B+"🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts":"root-command.test.ts",B+"🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts":"trampoline.test.ts",B+"🚪️door/🧪️tests/🟦️.ts":"door-main.test.ts"}
sha=lambda b:hashlib.sha256(b).hexdigest()
def write(path,data):os.makedirs(os.path.dirname(path),exist_ok=True);open(path,"wb").write(data)
def put(stage,path,base,text):
    d=json.load(open(H+stage+"/stage.json"));d["bases"][path]=sha(base);write(H+stage+"/base/"+sha(base),base);write(H+stage+"/tree/"+path,text);json.dump(d,open(H+stage+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
for path,name in FILES.items():
    live=open(path,"rb").read();new=open(O+name,"rb").read();assert live!=new
    for stage in("a-waiting-command-waits-outside-and-asks-the-warden-stage","wait-outside-joint-CHECK-ONLY-stage"):put(stage,path,live,new)
    put("waiting-small-way-back-1-stage",path,new,live)
print(len(FILES),"files put in")
