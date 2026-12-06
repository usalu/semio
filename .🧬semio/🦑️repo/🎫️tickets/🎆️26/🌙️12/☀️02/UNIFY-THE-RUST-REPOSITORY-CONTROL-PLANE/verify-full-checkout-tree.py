"""🌳 Run bounded nonmatching and positive full-checkout public tree queries."""
from pathlib import Path
import hashlib,json,os,subprocess,sys,time
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();binary=Path(sys.argv[1]).resolve();tag=sys.argv[2];sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before=sha(binary);rows=[]
for query in (tuple(sys.argv[3:]) if len(sys.argv)>3 else ("qzxvjkqp","infinite")):
 args=[binary,"--lang=en","--json","tree","monorepo",query];started=time.monotonic()
 try:
  result=subprocess.run(args,cwd=root,env=dict(os.environ,SEMIO_REPO_PROFILE="1"),capture_output=True,timeout=90);elapsed=(time.monotonic()-started)*1000;record={"query":query,"ms":elapsed,"exit":result.returncode,"stdoutSha256":hashlib.sha256(result.stdout).hexdigest(),"stderr":result.stderr.decode(errors="replace")[-12000:]};assert result.returncode==0,record;document=json.loads(result.stdout);stack=[document];nodes=0;matched=0
  while stack:
   node=stack.pop();nodes+=1
   if query in str(node.get("Label","")).lower() or query in str(node.get("ID","")).lower():matched+=1
   stack.extend(node.get("Children") or [])
  record.update(nodes=nodes,matchingLabels=matched);assert nodes>=1 and (query!="infinite" or matched>0),record;rows.append(record)
 except subprocess.TimeoutExpired as e:rows.append({"query":query,"timeoutSeconds":90,"stderr":(e.stderr or b"").decode(errors="replace")[-2000:]});break
assert sha(binary)==before;(G/"routes"/("full-tree-"+tag+".json")).write_text(json.dumps({"binary":str(binary),"sha256":before,"rows":rows},indent=2));print(json.dumps(rows))
