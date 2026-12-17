import os
R=os.environ["R"]
p=R+"/🟦️.ts"
s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1,a[:60]
    s=s.replace(a,b)
sub(''' const kept:FleetEventV1[]=[],by=(stamp:string):string=>stamp.split("-").slice(2).join("-");
 const audit=(event:FleetEventV1,head:string):void=>{''',''' const kept:FleetEventV1[]=[],by=(stamp:string):string=>stamp.split("-").slice(2).join("-"),batch=new Map<string,string|null>();
 const keep=(event:FleetEventV1):void=>{kept.push(event);if(event.operation==="put"||event.operation==="delete")batch.set(event.path,event.operation==="put"?shortSha(event.sha256)!:null);};
 const audit=(event:FleetEventV1,head:string,reason?:string):void=>{''')
sub('''sha256:event.sha256,base:event.base??null,head})}\\n`);''','''sha256:event.sha256,base:event.base??null,head,...reason===undefined?{}:{reason}})}\\n`);''')
sub(''' for(const event of events){
  const id=event.operation==="put"&&event.sha256!==undefined&&!sealed(event.path)&&!event.path.startsWith(".git/")?replica.book.find(event.path):undefined;
''',''' for(const event of events){
  const id=event.operation==="put"&&event.sha256!==undefined&&!sealed(event.path)&&!event.path.startsWith(".git/")?replica.book.find(event.path):undefined;
  if(id!==undefined&&event.reassert===true){
   const here=batch.has(event.path)?batch.get(event.path)!:replica.manifest.live(id)&&replica.manifest.operationAt(id)==="put"?shortSha(replica.manifest.shaAt(id)):null;
   if(here!==null&&here!==shortSha(event.sha256)){
    audit(event,here,"echo");
    noteOnce(replica,`echo-refused:${event.path}:${event.hlc}`,{event:"echo-refused",path:event.path,origin,hlc:event.hlc,reason:"echo-refused",loser:event.sha256,message:`echo=${shortSha(event.sha256)} base=${shortSha(event.base)} head=${here.slice(0,12)}`});
    continue;
   }
   if(batch.get(event.path)===null){keep(event);continue;}
  }
''')
a=s.index("function holdStalePuts"); b=s.index("const reasserted=new WeakMap")
s=s[:a]+s[a:b].replace("kept.push(event);continue;","keep(event);continue;")+s[b:]
open(p,"w").write(s)
