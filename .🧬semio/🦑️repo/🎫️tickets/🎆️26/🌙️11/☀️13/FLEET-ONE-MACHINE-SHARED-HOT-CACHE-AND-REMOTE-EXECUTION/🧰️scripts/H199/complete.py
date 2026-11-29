"""H199: exit 0 when every file of the list has a ran row in the jsonl. usage: complete.py <jsonl> <list>"""
import json,os,sys
out,lst=sys.argv[1:3]
files=[l.strip() for l in open(lst,encoding="utf8") if l.strip()]
done={json.loads(l)["file"] for l in open(out,encoding="utf8") if l.strip() and json.loads(l).get("kind")=="ran"} if os.path.exists(out) else set()
sys.exit(0 if all(f in done for f in files) else 1)
