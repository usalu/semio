"""🧹 Stage identity-aware reaping for a captured worker coordinator."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
p=Path(__file__).parent
g=p/"🗑️generated"
capture=g/"worker-teardown-peer-dec13.zip"
with ZipFile(capture) as z:
 m=json.loads(z.read("manifest.json"))
 path=next(k for k in m["live"] if "slice-pool/🧹️reap/" in k)
 rows=[m["entries"][path]]+[r for r in m["matches"] if r["path"]==path]
 head=max(rows,key=lambda r:r["hlc"])
 base=head["sha256"]
 assert base=="1b10781f14da3f3f2f6a7f3905921ab1888fd90bab07a404e060dff8f347d3ee"
 original=z.read("peer/"+base)
 assert sha256(original).hexdigest()==base
 source=original.decode()
source=source.replace('import {processPidExistsV1}', 'import {processPidExistsV1,readProcessStartV1}')
start=source.index('export function createReaperV1(')
end=source.index('/** 🪦 Accepts',start)
replacement=r"""export function createReaperV1({list=listProcessesV1,send=(pid,signal)=>{try{process.kill(pid,signal);}catch{}},graceMilliseconds=SLICE_GRACE_MILLISECONDS_V1,read=readProcessStartV1,reconcileMilliseconds=5000}={}){
 const victims=(table,scope,tracked=new Map())=>{
  const present=new Map(table.map(row=>[row.pid,row])),roots=new Set();
  for(const [pid,start] of tracked)if(present.has(pid)&&read(pid)===start)roots.add(pid);
  for(const pid of scope.pids??[])if(present.has(pid)&&!tracked.has(pid))roots.add(pid);
  for(const row of table)if(scope.match?.(row)&&!tracked.has(row.pid))roots.add(row.pid);
  const parents=new Map(table.map(row=>[row.pid,row.ppid])),mine=new Set();
  for(let pid=process.pid;pid>1&&!mine.has(pid);pid=parents.get(pid))mine.add(pid);
  const foreign=withDescendantsV1(table,table.filter(row=>row.service===true&&!mine.has(row.pid)).map(row=>row.pid));
  return [...withDescendantsV1(table,roots)].filter(pid=>pid!==process.pid&&!foreign.has(pid));
 };
 return{
  victims:scope=>victims(list(),scope),
  async reap(scope,grace=graceMilliseconds){
   const tracked=new Map(),interrupted=new Set(),killed=new Set();
   const observe=()=>{
    const table=list();
    for(const pid of victims(table,scope,tracked)){
     const start=read(pid);
     if(typeof start!=="number")throw new Error("unreadable owned process identity: "+pid);
     if(!tracked.has(pid))tracked.set(pid,start);
    }
    const living=[];
    for(const [pid,start] of tracked){
     const current=read(pid);
     if(current==="unknown")throw new Error("unreadable owned process identity: "+pid);
     if(current===start)living.push(pid);
    }
    return living;
   };
   const signal=(pids,kind,sent)=>{for(const pid of pids){if(sent.has(pid))continue;if(read(pid)!==tracked.get(pid))continue;send(pid,kind);sent.add(pid);}};
   let living=observe(),count=living.length;
   signal(living,"SIGINT",interrupted);
   const graceEnd=performance.now()+Math.max(0,grace);
   while(living.length&&performance.now()<graceEnd){
    await new Promise(resolve=>setTimeout(resolve,Math.min(50,Math.max(1,graceEnd-performance.now()))));
    living=observe();signal(living,"SIGINT",interrupted);
   }
   const end=performance.now()+Math.max(0,reconcileMilliseconds);
   while(living.length){
    signal(living,"SIGKILL",killed);
    if(performance.now()>=end)throw new Error("owned process teardown could not be verified");
    await new Promise(resolve=>setTimeout(resolve,Math.min(50,Math.max(1,end-performance.now()))));
    living=observe();
   }
   return count;
  },
  killNow(scope){for(const pid of victims(list(),scope)){const start=read(pid);if(typeof start==="number"&&read(pid)===start)send(pid,"SIGKILL");}},
 };
}

"""
source=source[:start]+replacement+source[end:]
stage={"id":"worker-identity-reap-partial-dec13","title":"Track Owned Process Identities During Reaping","bases":{path:base},"deletes":[],"limitations":"Partial: no launch containment or reservation-release integration"}
candidate=source.encode()
out=g/"worker-identity-reap-partial-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 for name,data in {"stage.json":json.dumps(stage,ensure_ascii=False).encode(),"tree/"+path:candidate}.items():z.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
(g/"worker-identity-reap-modules-dec13.json").write_text(json.dumps({"path":path,"base":base,"sha":sha256(candidate).hexdigest(),"body":source},ensure_ascii=False))
print(json.dumps({"stage":sha256(out.read_bytes()).hexdigest(),"candidate":sha256(candidate).hexdigest(),"base":base}))
