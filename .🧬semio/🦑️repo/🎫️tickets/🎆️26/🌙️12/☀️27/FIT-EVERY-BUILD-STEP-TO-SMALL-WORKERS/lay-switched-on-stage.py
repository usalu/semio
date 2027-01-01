"""🎚️ Lays the last landing of waiting small, `waiting-outside-is-switched-on-stage`: one file, the list of commands that may wait outside, empty until then. It lands only when every running Mac has all of the two stages before it. Also a joint stage of all three for the tests, and the way back (the empty list again). Overwrites only these three. usage, from the checkout root: python3 -I lay-switched-on-stage.py"""
import hashlib,json,os,shutil
H=os.path.expanduser("~/.local/share/semio/");O=os.path.join(os.path.dirname(os.path.abspath(__file__)),"outside/");P="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🔣️.json"
empty,full=(open(O+n,"rb").read() for n in("policy.json","policy-filled.json"));sha=lambda b:hashlib.sha256(b).hexdigest();a,b=json.loads(empty),json.loads(full);assert a["commands"]==[] and {**b,"commands":[]}==a
assert open(H+"a-waiting-command-waits-outside-and-asks-the-warden-stage/tree/"+P,"rb").read()==empty
def lay(name,title,old,new,after):
    S=H+name+"/";os.makedirs(S+"base",exist_ok=True);os.makedirs(os.path.dirname(S+"tree/"+P),exist_ok=True);open(S+"base/"+sha(old),"wb").write(old);open(S+"tree/"+P,"wb").write(new)
    json.dump({"version":1,"id":name,"lane":"agent","after":after,"title":title,"bases":{P:sha(old)},"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
lay("waiting-outside-is-switched-on-stage","waiting outside is switched on: eight commands may leave the queue",empty,full,["a-waiting-command-waits-outside-and-asks-the-warden-stage"])
lay("waiting-outside-is-switched-off-again-stage","way back: no command waits outside any more",full,empty,["waiting-outside-is-switched-on-stage"])
J=H+"wait-outside-switched-on-CHECK-ONLY-stage";shutil.copytree(H+"wait-outside-joint-CHECK-ONLY-stage",J,dirs_exist_ok=True);open(J+"/tree/"+P,"wb").write(full);d=json.load(open(J+"/stage.json"));d["id"]="wait-outside-switched-on-CHECK-ONLY-stage";json.dump(d,open(J+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print("one file, commands:",[" ".join(x) for x in b["commands"]])
