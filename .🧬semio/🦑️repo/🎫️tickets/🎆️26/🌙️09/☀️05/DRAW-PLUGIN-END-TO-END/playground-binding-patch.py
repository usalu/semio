from pathlib import Path
import difflib,sys
p=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts')
s=p.read_text();t=s
old='requireIssuedResourceControlDescendantV1,requireIssuedResourceControlRefinementV1,scriptInvocationEnvironment'
new='requireIssuedResourceControlDescendantV1,requireIssuedResourceControlRefinementV1,requireIssuedResourceControlInvocationV1,withIssuedResourceOperationV1,scriptInvocationEnvironment'
assert t.count(old)==1;t=t.replace(old,new,1)
marker='\n/** 📸️ Retains one observed checkout cut inside the exact issued React s request. */'
insert='''
type GuardedStageTokenV1=Readonly<{version:1}>;
type HeldStageBytesV1=Readonly<{path:string;base:string|null;after:string|null;bytes:Uint8Array|null}>;
const heldStages=new WeakMap<object,Readonly<{workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl;argv:readonly string[];entries:readonly HeldStageBytesV1[]}>>();

/** 🛂️ Requires stage bytes held by the exact issued playground request and control. */
export function requireOwnedPlaygroundStageV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,value:unknown):void{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(!value||typeof value!=="object")throw Error("Actual held stage required");
 const owner=heldStages.get(value);
 if(!owner||owner.invocation!==invocation||owner.workspace!==resolve(workspace)||JSON.stringify(owner.argv)!==JSON.stringify(argv))throw Error("Exact original playground stage required");
 requireIssuedResourceControlRefinementV1(owner.control,control);
 checkResourceLeaseControl(control);
}

/** 🧷️ Retains captured stage bytes while the overlay writer and original playground control remain held. */
export async function withOwnedPlaygroundStageV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,stageRequest:import("../../../🏗️build/🚉️land/🎭️stage-run/🟦️.ts").StageRunRequestV1,ports:import("../../../🏗️build/🚉️land/🎭️stage-run/🟦️.ts").StageRunPortsV1,body:(stage:GuardedStageTokenV1)=>Promise<T>):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(resolve(stageRequest.root)!==resolve(workspace))throw Error("Exact stage workspace required");
 return withIssuedResourceOperationV1(control,async()=>{
  const {withStageOverlayV1}=await import("../../../🏗️build/🚉️land/🎭️stage-run/🟦️.ts");
  return withStageOverlayV1({...stageRequest,signal:control.signal},ports,async(_overlay,changeset)=>{
   const entries=changeset.entries.map(entry=>{
    const bytes=entry.op==="write"?changeset.bytes.get(entry.path):undefined;
    if(entry.op==="write"&&(!bytes||createHash("sha256").update(bytes).digest("hex")!==entry.after))throw Error("Exact staged payload required");
    return Object.freeze({path:entry.path,base:entry.base,after:entry.after,bytes:bytes?Uint8Array.from(bytes):null});
   });
   const token=Object.freeze({version:1 as const});heldStages.set(token,{workspace:resolve(workspace),invocation,control,argv:Object.freeze([...argv]),entries:Object.freeze(entries)});
   try{requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,token);return await body(token);}
   finally{heldStages.delete(token);}
  });
 });
}
'''
assert t.count(marker)==1;t=t.replace(marker,'\n'+insert+marker,1)
if '--source' in sys.argv:sys.stdout.write(t)
else:Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/playground-stage-binding.patch').write_text(''.join(difflib.unified_diff(s.splitlines(True),t.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p))))
