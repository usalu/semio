"""🚏️ Stages bounded, cancellable queueing of the land gates on a fleet worker (after stage-landfix). Argument `test` stops before the implementation (red run)."""
import os,sys,shutil,json,hashlib
D=os.path.expanduser('~/.local/share/semio/cache-hits'); R='/Users/ueli/Documents/semio/'; S=D+'/stage-landqueue'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
POLICY=L+'🔣️.json'; SCHEMA=L+'🧬️schema/🔣️.json'; TEXTS=L+'📖️texts/🔣️.json'; REMOTE=L+'🛰️remote/🟦️.ts'; TEST=L+'🧪️tests/🔮️predicted-wait/🟦️.ts'; VECTORS=L+'🧪️tests/🔮️predicted-wait/🔣️.json'
sha=lambda b: hashlib.sha256(b).hexdigest()
if not os.path.exists(S):
    bases={}
    for path in [POLICY,SCHEMA,TEXTS,REMOTE,TEST]:
        source=(D+'/stage-landfix/tree/'+path) if path==POLICY else R+path
        data=open(source,'rb').read(); bases[path]=sha(data)
        for target in [S+'/tree/'+path,S+'/base/'+bases[path]]:
            os.makedirs(os.path.dirname(target),exist_ok=True); open(target,'wb').write(data)
    bases[VECTORS]=None
    json.dump({'version':1,'id':'stage-landqueue','lane':'fleet-cache-hits','title':'land gates queue on a fleet worker for a bounded time','bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
def edit(path,old,new):
    file=S+'/tree/'+path; t=open(file).read()
    if new in t: return
    assert t.count(old)==1,(path,old[:70]); open(file,'w').write(t.replace(old,new))
vectors={"version":1,"cases":[
 {"name":"a worker takes the queued gate after 90 s","freeAfterSeconds":90,"cancelAfterSeconds":None,"expect":{"kind":"verdict","reason":None,"endsAtSeconds":90}},
 {"name":"the landing is cancelled while the gate is queued","freeAfterSeconds":None,"cancelAfterSeconds":45,"expect":{"kind":"unavailable","reason":"cancelled","endsAtSeconds":45}},
 {"name":"no worker takes the gate within the bound, so it runs here","freeAfterSeconds":None,"cancelAfterSeconds":None,"expect":{"kind":"unavailable","reason":"queue-timeout","endsAtSeconds":600}}]}
open(S+'/tree/'+VECTORS,'w').write(json.dumps(vectors,ensure_ascii=False,indent=1)+'\n')
edit(TEST,'import {landRemoteFleetV1} from "../../🛰️remote/🟦️.ts";\n','import {landRemoteFleetV1} from "../../🛰️remote/🟦️.ts";\nimport vectors from "./🔣️.json" with {type:"json"};\n')
t=open(S+'/tree/'+TEST).read()
if 'a queued gate' not in t: open(S+'/tree/'+TEST,'w').write(t+'''
test("a queued gate is queued on the worker for at most the declared bound, says where it stands, ends at once when cancelled and runs here when the bound is over",async()=>{
 expect(rule.queueSeconds).toBe(600);
 for(const row of vectors.cases){
  let clock=0;const notices:string[]=[],cancel=new AbortController(),asked:{queue?:boolean;queueMilliseconds?:number}[]=[];
  const offload=(async(input:{queue?:boolean;queueMilliseconds?:number;signal?:AbortSignal;onStage?:(stage:string)=>void})=>{
   asked.push(input);input.onStage?.("QUEUED");
   for(let spin=0;spin<100000&&!input.signal?.aborted&&(row.freeAfterSeconds===null||clock<row.freeAfterSeconds*1000);spin++)await Promise.resolve();
   if(input.signal?.aborted)return {kind:"local",reason:"cancelled",detail:""};
   input.onStage?.("EXECUTING");return done;
  }) as never;
  const sleep=async(milliseconds:number,signal?:AbortSignal)=>{await Promise.resolve();if(signal?.aborted)throw new Error("aborted");clock+=milliseconds;if(row.cancelAfterSeconds!==null&&clock>=row.cancelAfterSeconds*1000)cancel.abort();};
  const answer=await landRemoteFleetV1("/root",{},{offload,now:()=>clock,sleep},limits)({gate,changeset,language:"en",notice:line=>notices.push(line),signal:cancel.signal});
  expect(answer.kind,row.name).toBe(row.expect.kind);
  if(answer.kind==="unavailable")expect(answer.reason,row.name).toBe(row.expect.reason!);
  expect(Math.round(clock/1000),row.name).toBe(row.expect.endsAtSeconds);
  expect(asked[0],row.name).toMatchObject({queue:true,queueMilliseconds:rule.queueSeconds*1000});
  expect(notices.length,row.name+": a line per poll while queued").toBeGreaterThan(0);
  expect(notices[0]).toContain("queued");
 }
});
''')
edit(SCHEMA,'"testSeconds", "parallel", "waitSeconds", "pollSeconds", "detailCharacters"], "properties": {','"testSeconds", "parallel", "waitSeconds", "queueSeconds", "pollSeconds", "detailCharacters"], "properties": {"queueSeconds": {"type": "integer", "minimum": 0}, ')
edit(POLICY,'"waitSeconds": 60, "pollSeconds": 15','"waitSeconds": 60, "queueSeconds": 600, "pollSeconds": 15')
if sys.argv[1:]!=['test']:
    edit(TEXTS,'    "remote.waiting": {','''    "remote.queued": {
      "en": "{gate}: queued on a fleet worker ({waited} of at most {maximum} s, then it runs here); Ctrl-C cancels",
      "de": "{gate}: bei einem Flottenrechner eingereiht ({waited} von höchstens {maximum} s, danach läuft es hier); Strg-C bricht ab"
    },
    "remote.waiting": {''')
    edit(REMOTE,'const attempt=async(request:Parameters<LandRemotePortV1>[0],paths:readonly string[],signal:AbortSignal|undefined):Promise<CheckoutTestOutcomeV1>=>{\n','const attempt=async(request:Parameters<LandRemotePortV1>[0],paths:readonly string[],signal:AbortSignal|undefined,until:number):Promise<CheckoutTestOutcomeV1>=>{\n')
    edit(REMOTE,'  return (ports.offload??offloadCheckoutTestV1)({root,','''  const queueMilliseconds=Math.max(0,until-now()),spent=new AbortController(),over=new AbortController();let watching=false;
  const watch=async():Promise<void>=>{
   for(;;){
    try{await sleep(Math.max(0,Math.min(rule.pollSeconds*1000,until-now())),over.signal);}catch{return;}
    if(over.signal.aborted)return;
    if(now()>=until){spent.abort();return;}
    request.notice?.(landTextV1(request.language,"remote.queued",{gate:request.gate.kind,waited:Math.round((now()-until)/1000)+rule.queueSeconds,maximum:rule.queueSeconds}));
   }
  };
  const onStage=(stage:string):void=>{if(stage==="EXECUTING")over.abort();else if(stage==="QUEUED"&&!watching){watching=true;void watch();}};
  const stopped=signal===undefined?spent.signal:AbortSignal.any([signal,spent.signal]);
  try{
   const done=await (ports.offload??offloadCheckoutTestV1)({root,''')
    edit(REMOTE,'language:request.language,claim,...signal?{signal}:{}});\n };','''language:request.language,claim,...queueMilliseconds>0?{queue:true,queueMilliseconds,onStage,signal:stopped}:{...signal?{signal}:{}}});
   return spent.signal.aborted&&done.kind==="local"?{kind:"local",reason:"queue-timeout",detail:rule.queueSeconds+" s"}:done;
  }finally{over.abort();}
 };''')
    edit(REMOTE,'const begin=now(),until=begin+rule.waitSeconds*1000;','const begin=now(),until=begin+rule.waitSeconds*1000,queueUntil=begin+rule.queueSeconds*1000;')
    edit(REMOTE,'const done=await attempt(request,paths,signal);','const done=await attempt(request,paths,signal,queueUntil);')
    edit(REMOTE,'While every worker is busy','A gate is queued on a worker (`queue` of the offload) for at most `remote.queueSeconds` from its start, naming every `remote.pollSeconds` where it stands (`remote.queued`), ends at once when cancelled and, when the bound is over before a worker started it, answers `queue-timeout` so the caller runs it here; `0` asks `if-idle` only. While every worker is busy')
print('patched')
