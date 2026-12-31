"""🗂️ One full listing of a machine: name, size and time of every file in source and ticket folders. Folders only, up to 2,000 a question, one at a time with a pause; stops when attest of the machine stands for three minutes and goes on from there at the next start. Reads no file. Build output, caches, .git and private names are not entered.
Usage: python3 -I full-listing.py <m22> [pause in s=2] [--gentle: only 01:00 to 05:00, stops at a round over 180 s or when the machine's memory guard is not calm; g1-m12 has no guard, there only the round and an answer over 60 s count] [--day: gentle, but at any hour]   writes ~/.local/share/semio/<m>-full.json"""
import json,os,re,sys,time
ns={};exec(open(os.path.expanduser("~/.local/share/semio/mesh_ask.py")).read(),ns);ask=ns["ask"]
m=sys.argv[1];pause=float(sys.argv[2]) if len(sys.argv)>2 else 2;F=os.path.expanduser(f"~/.local/share/semio/{m}-full.json");SKIP={".git",".cache",".nx","node_modules","target","dist","📤️dist","🗑️generated","🗑generated","🤖️generated","🤖generated","__pycache__",".venv","⚡️cache","test-results","bazel-out",".DS_Store","secrets"};PRIVATE=re.compile(r"^(\.env.*|\.npmrc|\.netrc|id_(rsa|ed25519|ecdsa)|credentials.*|.*\.(pem|key|p12|pfx|jks)|settings\.local\.json)$")
S=json.load(open(F)) if os.path.isfile(F) else {"started":time.time(),"todo":[""],"files":{},"open":[],"cut":[],"links":0,"asked":0,"done":False}
say=lambda *a:print(time.strftime("%T"),m,*a,flush=True)
def save():json.dump(S,open(F+".new","w"),ensure_ascii=False);os.replace(F+".new",F)
while S["todo"]:
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
    age=time.time()-os.path.getmtime(f"/Users/Shared/semio-store/v1/origins/g1-{m}/attest.json")
    if age>180:save();say(f"STOP: attest stands for {age:.0f} s;",len(S["todo"]),"folders to go");sys.exit(3)
    if "--gentle" in sys.argv:
        o=lambda f:json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/{f}")) if os.path.isfile(f"/Users/Shared/semio-store/v1/origins/g1-{m}/{f}") else {"turnMs":0};turn,g=o("activity.json")["turnMs"]/1000,o("memory.json");hour=time.localtime().tm_hour
        why="round of %d s"%turn if turn>180 else "guard at "+str(g.get("level")) if m!="m12" and g.get("level")!="calm" else "guard silent" if m!="m12" and time.time()-g.get("atMs",0)/1000>300 else "the night is over" if "--day" not in sys.argv and not 1<=hour<5 else "sync false for the store" if o("attest.json").get("sync") is None else None
        if why:save();say("STOP, gentle:",why,";",len(S["todo"]),"folders to go");sys.exit(5 if why=="the night is over" else 4)
    part,S["todo"]=S["todo"][:2000],S["todo"][2000:];began=time.time();rows,left=ask(m,"listing",part,size=2000 if m!="m12" else 500,partly=True);slow=time.time()-began;S["asked"]+=1;S["open"]+=left
    for r in rows:
        if r.get("entries") is None:
            if r.get("error")!="missing":S["open"].append(r["dir"])
            continue
        for name,kind,size,when in r["entries"]:
            if name in SKIP or PRIVATE.match(name):continue
            p=f"{r['dir']}/{name}" if r["dir"] else name
            if kind=="f":S["files"][p]=[size,int(when)]
            elif kind=="d":S["todo"].append(p)
            else:S["links"]+=1
    if S["asked"]%5==0:save();say("questions",S["asked"],"files",len(S["files"]),"folders to go",len(S["todo"]),"open",len(S["open"]))
    if m=="m12" and slow>60:save();say("STOP, gentle: an answer took",round(slow),"s");sys.exit(4)
    time.sleep(pause)
S["done"]=True;S["ended"]=time.time();save();say("END questions",S["asked"],"files",len(S["files"]),"folders without answer",len(S["open"]),"links",S["links"],round(time.time()-S["started"]),"s")
