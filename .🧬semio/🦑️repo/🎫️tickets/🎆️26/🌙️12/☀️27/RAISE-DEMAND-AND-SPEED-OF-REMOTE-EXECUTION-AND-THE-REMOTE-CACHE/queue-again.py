"""🔁️ Takes away the results of jobs that never began (exit null), so that the queue runner tries them anew. Usage: python3 -I queue-again.py <machine> <job id>…"""
import json,os,sys
p=os.path.expanduser(f"~/.local/share/semio/rce-logs/20261231/queue-{sys.argv[1]}.results.jsonl");r=[l for l in open(p,encoding="utf8") if l.strip()];k=[l for l in r if not (json.loads(l)["id"] in sys.argv[2:] and json.loads(l)["exit"] is None)]
open(p+".new","w",encoding="utf8").write("".join(k));os.rename(p+".new",p);print("again:",len(r)-len(k))
