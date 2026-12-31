"""⏬️ Puts one or more jobs at the end of the queue of a machine, in the order given. Usage: python3 -I queue-add.py <machine> '<json of a job>'…  A job: {"id","folder","workspace","packages","action","kind"?,"seconds"?,"memory"?,"first"?,"last"?}"""
import json,os,sys
S=os.path.expanduser("~/.local/share/semio/");L=S+"rce-logs/20261231/";W=sys.argv[1];Q=L+f"queue-{W}.jsonl";rows=lambda p:[json.loads(l) for l in open(p,encoding="utf8") if l.strip()] if os.path.exists(p) else []
q=rows(Q);done={r["id"] for r in rows(Q.replace(".jsonl",".results.jsonl"))};new=[]
for text in sys.argv[2:]:
    j=json.loads(text);f=S+j["folder"];assert os.path.exists(f"{f}/{j['workspace']}/Cargo.toml"),j["folder"];assert j["id"] not in {x["id"] for x in q},j["id"]
    new.append({"id":j["id"],"memory":j.get("memory",3072),"first":j.get("first",27.5),"last":j.get("last",26),"seconds":j.get("seconds",3600),"words":["--platform=darwin-arm64","--source="+f,"--action="+j["action"],"--configuration=prototype",*([j["kind"]] if j.get("kind") else []),"--packages="+j["packages"],f"--output={S}{j['id']}-out",j["workspace"]]})
q=q+new;open(Q+".new","w",encoding="utf8").write("".join(json.dumps(x,ensure_ascii=False)+"\n" for x in q));os.rename(Q+".new",Q);print([x["id"] for x in q if x["id"] not in done])
