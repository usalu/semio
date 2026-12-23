"""🔂️ Adds "taken, refused, put back" to the queued-gate test and gives both queue phases one bound (on top of patch-landqueue.py). Argument `test` stops before the implementation (red run)."""
import os,sys,json
D=os.path.expanduser('~/.local/share/semio/cache-hits'); S=D+'/stage-landqueue/tree/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
TEST=S+L+'🧪️tests/🔮️predicted-wait/🟦️.ts'; VECTORS=S+L+'🧪️tests/🔮️predicted-wait/🔣️.json'; REMOTE=S+L+'🛰️remote/🟦️.ts'
def case(name,stages,done,cancel,kind,reason,ends): return {"name":name,"stages":stages,"doneAtSeconds":done,"cancelAfterSeconds":cancel,"expect":{"kind":kind,"reason":reason,"endsAtSeconds":ends}}
Q,X="QUEUED","EXECUTING"
cases=[case("a worker takes the queued gate after 90 s",[[0,Q],[90,X]],100,None,"verdict",None,100),
 case("the landing is cancelled while the gate is queued",[[0,Q]],None,45,"unavailable","cancelled",45),
 case("no worker takes the gate within the bound, so it runs here",[[0,Q]],None,None,"unavailable","queue-timeout",600),
 case("taken, refused, put back and taken again",[[0,Q],[60,X],[120,Q],[200,X]],700,None,"verdict",None,700),
 case("taken, refused and put back for good: the queued time shares one bound",[[0,Q],[60,X],[120,Q]],None,None,"unavailable","queue-timeout",600)]
open(VECTORS,'w').write(json.dumps({"version":1,"cases":cases},ensure_ascii=False,indent=1)+'\n')
t=open(TEST).read(); t=t[:t.index('\ntest("a queued gate')]; open(TEST,'w').write(t+open(D+'/queued-case.ts').read())
def edit(old,new):
    t=open(REMOTE).read()
    if new in t: return
    assert t.count(old)==1,old[:70]; open(REMOTE,'w').write(t.replace(old,new))
if sys.argv[1:]!=['test']:
    edit('spent=new AbortController(),over=new AbortController();let watching=false;\n  const watch=async():Promise<void>=>{','spent=new AbortController();let over:AbortController|undefined;\n  const watch=async(over:AbortController):Promise<void>=>{')
    edit('const onStage=(stage:string):void=>{if(stage==="EXECUTING")over.abort();else if(stage==="QUEUED"&&!watching){watching=true;void watch();}};','const onStage=(stage:string):void=>{if(stage==="EXECUTING"){over?.abort();over=undefined;}else if(stage==="QUEUED"&&over===undefined)void watch(over=new AbortController());};\n  const execute:typeof executeOffloadV1=spec=>(ports.execute??executeOffloadV1)({...spec,requeueMilliseconds:queueMilliseconds});')
    edit('...queueMilliseconds>0?{queue:true,queueMilliseconds,onStage,signal:stopped}:','...queueMilliseconds>0?{queue:true,queueMilliseconds,onStage,signal:stopped,ports:{execute}}:')
    edit('}finally{over.abort();}','}finally{over?.abort();}')
    edit('export type LandRemoteSeamsV1=Readonly<{offload?:typeof offloadCheckoutTestV1;','export type LandRemoteSeamsV1=Readonly<{offload?:typeof offloadCheckoutTestV1;execute?:typeof executeOffloadV1;')
    edit('import {checkoutTestMemoRootV1,','import {executeOffloadV1} from "../../🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts";\nimport {checkoutTestMemoRootV1,')
    edit('A gate is queued on a worker (`queue` of the offload) for at most `remote.queueSeconds` from its start,','A gate is queued on a worker (`queue` of the offload) for at most `remote.queueSeconds` from its start, the time a worker that refused it puts it back included (`requeue` of the client has the same bound),')
print('patched')
