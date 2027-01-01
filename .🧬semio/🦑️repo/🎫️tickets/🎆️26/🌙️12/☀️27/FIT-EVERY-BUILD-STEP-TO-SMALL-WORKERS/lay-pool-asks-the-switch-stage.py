"""🧱 Lays the stage `the-owner-pool-asks-the-refresh-switch-stage` from live's text: exact replacements, each must match once. usage, from the checkout root: python3 -I lay-pool-asks-the-switch-stage.py"""
import hashlib,json,os,shutil,sys
NAME="the-owner-pool-asks-the-refresh-switch-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🏊️pool/"
edits={P+"🟦️.ts":[
('import type{RemoteExecutionSidecarContextV1}from"../🧰️shared/🟦️.ts";\n','import type{RemoteExecutionSidecarContextV1}from"../🧰️shared/🟦️.ts";\nimport{graphRefreshesItselfV1}from"../🕸️graph/🔄️refresh/🟦️.ts";\n'),
('Joins every wave of the owner pool that another machine publishes. */','Joins every wave of the owner pool that another machine publishes. Without a wave to work the server starts a whole read to publish one only while the declared switch lets whole reads start by themselves. */'),
('ports:Readonly<{run?:typeof runOwnerPoolV1;host?:()=>string}>={}','ports:Readonly<{run?:typeof runOwnerPoolV1;host?:()=>string;refreshesItself?:()=>boolean}>={}'),
('starved=server?(async():Promise<void>=>{','starved=server&&(ports.refreshesItself??graphRefreshesItselfV1)()?(async():Promise<void>=>{')],
P+"🧪️tests/🟦️.ts":[
('import{runPool}from"../🟦️.ts";\n','import{runPool}from"../🟦️.ts";\nimport{graphRefreshesItselfV1}from"../../🕸️graph/🔄️refresh/🟦️.ts";\n'),
(' expect(handed).toEqual([item.ownHost]);\n});\n',''' expect(handed).toEqual([item.ownHost]);
});

for(const item of fixture.starters)test(item.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),starts:boolean[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:item.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,...item.refreshesItself===null?{}:{refreshesItself:()=>item.refreshesItself as boolean},run:async options=>{starts.push((options as {starved?:unknown}).starved!==undefined);}});
 expect(starts).toEqual([item.starts??graphRefreshesItselfV1()]);
});
''')]}
if os.path.exists(S):
 if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
 shutil.rmtree(S)
bases={};os.makedirs(S+"/base")
def put(path,raw,text):
 bases[path]=hashlib.sha256(raw).hexdigest();open(S+"/base/"+bases[path],"wb").write(raw);os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
for path,pairs in edits.items():
 raw=open(path,"rb").read();text=raw.decode()
 for old,new in pairs:
  if text.count(old)!=1:sys.exit(f"{path}: {text.count(old)} matches for {old[:80]!r}")
  text=text.replace(old,new)
 put(path,raw,text)
path=P+"🧪️tests/🔣️.json";raw=open(path,"rb").read();held=json.loads(raw);server=next(x["origin"] for x in held["cases"] if x["ownHost"] is not None);worker=next(x["origin"] for x in held["cases"] if x["ownHost"] is None)
held["starters"]=[{"name":"the server starts no whole read for the pool while the switch is off","origin":server,"refreshesItself":False,"starts":False},{"name":"the server starts a whole read for the pool while the switch is on","origin":server,"refreshesItself":True,"starts":True},{"name":"a worker never starts a whole read for the pool","origin":worker,"refreshesItself":True,"starts":False},{"name":"the server follows the declared switch","origin":server,"refreshesItself":None,"starts":None}]
put(path,raw,json.dumps(held,ensure_ascii=False,indent=2)+"\n")
json.dump({"version":1,"id":NAME,"lane":"agent","title":"The owner pool starts a whole graph read only while the declared switch lets whole reads start by themselves","bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(S)
