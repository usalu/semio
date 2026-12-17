from pathlib import Path
import difflib,subprocess,sys
p=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts')
s=p.read_text();prior=Path(__file__).with_name('playground-binding-patch.py');t=subprocess.check_output([sys.executable,str(prior),'--source'],text=True)
def change(a,b):
 global t
 assert t.count(a)==1,(a,t.count(a));t=t.replace(a,b,1)
change('captureCheckoutSnapshotV1,checkoutSnapshotBaseOfV1', 'withGuardedCheckoutEditsV1,captureCheckoutSnapshotV1,checkoutSnapshotBaseOfV1')
change('borrow:boolean=false):Promise<PlaygroundSourceCutV1>{','borrow:boolean=false,held?:Readonly<{root:string;digest:string}>):Promise<PlaygroundSourceCutV1>{')
change(' const snapshot=digest===undefined?await captureCheckoutSnapshotV1(', ' const snapshot=held??(digest===undefined?await captureCheckoutSnapshotV1(')
change('return{root,digest};})();\n if(!borrow', 'return{root,digest};})());\n if(!borrow')
change(' registerRestartResumptionV1("playground-source-cut",argv=>sourceCutResumeArgumentsV1(argv,cut.sourceDigest),pid=>holdCheckoutSnapshotV1(workspace,checkoutSnapshotIdV1(cut.sourceDigest),process.env,pid));', ' if(!held)registerRestartResumptionV1("playground-source-cut",argv=>sourceCutResumeArgumentsV1(argv,cut.sourceDigest),pid=>holdCheckoutSnapshotV1(workspace,checkoutSnapshotIdV1(cut.sourceDigest),process.env,pid));')
change('retained:digest!==undefined});return cut;', 'retained:!held&&digest!==undefined});return cut;')
marker='\nexport type PlaygroundSourceOverlayV1='
new='''
/** 🧩 Captures a held staged candidate only through an owned playground preparation batch. */
export async function withOwnedGuardedPlaygroundPreparedCutV1<P,T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,stage:GuardedStageTokenV1,prepare:(control:ResourceLeaseControl,candidate:Readonly<{root:string;digest:string}>,capture:CapturePreparedCutV1)=>Promise<P|PreparationCutRetryV1>,body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,proof:P)=>Promise<T>):Promise<T>{
 requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,stage);
 if(rootDevPlaygroundRequestV1(argv)?.sourceCutDigest)throw Error("Guarded candidate cannot select a retained digest");
 const staged=heldStages.get(stage)!;
 const edits=await Promise.all(staged.entries.map(async entry=>{
  const facts=await lstat(join(workspace,...entry.path.split("/"))).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
  if(facts?.isSymbolicLink()||facts&&(!facts.isFile()||(facts.mode&0o111)!==0))throw Error("Guarded executable and non-file edits require mode custody");
  return {path:entry.path,base:entry.base,bytes:entry.bytes===null?null:Uint8Array.from(entry.bytes),executable:false};
 }));
 const excluded=new Set(checkoutSnapshotProtocolV1().excludeRootEntries),entries=playgroundSourceEntriesV1(await readdir(workspace),excluded);
 return withGuardedCheckoutEditsV1({workspace,entries,omitGeneratedOutputLinks:true,signal:control.signal},control,edits,async candidate=>{
  requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,stage);
  let cut:PlaygroundSourceCutV1|undefined,capturing=false;
  const capture:CapturePreparedCutV1=async(held,batch,batchControl,selected)=>{
   if(cut||capturing)throw Error("One guarded prepared source cut required");capturing=true;
   try{
    requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,stage);
    requireIssuedResourceControlRefinementV1(control,batchControl);
    const {requirePendingCargoPreparationBatchV1,requireHeldCargoPreparationV1}=await import("../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts");
    requirePendingCargoPreparationBatchV1(batch,held,batchControl);
    if(held.some(item=>resolve(requireHeldCargoPreparationV1(item,batchControl).root)!==resolve(workspace)))throw Error("Guarded batch workspace mismatch");
    const verified=await verifyCheckoutSnapshotV1(candidate.root,{signal:control.signal,strictLinks:true,immutableFiles:true});
    if(!verified.ok||verified.extra.length||verified.digest!==candidate.digest)throw Error("Guarded candidate changed before capture");
    cut=await captureOwnedPlaygroundSourceCutV1(workspace,invocation,argv,control,candidate.digest,selected,true,candidate);
    requirePendingCargoPreparationBatchV1(batch,held,batchControl);
    return cut;
   }catch(error){capturing=false;throw error;}
  };
  try{
   const proof=await prepare(control,Object.freeze({root:candidate.root,digest:candidate.digest}),capture);
   const retry=preparationCutRetryErrorV1(proof);if(retry)throw retry;
   if(!cut)throw Error("Guarded prepared source cut was not captured");
   requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,stage);
   requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control);
   const verified=await verifyCheckoutSnapshotV1(candidate.root,{signal:control.signal,strictLinks:true,immutableFiles:true});
   if(!verified.ok||verified.extra.length||verified.digest!==candidate.digest)throw Error("Guarded candidate changed before use");
   const result=await body(cut,control,proof as P);
   requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,stage);
   const after=await verifyCheckoutSnapshotV1(candidate.root,{signal:control.signal,strictLinks:true,immutableFiles:true});
   if(!after.ok||after.extra.length||after.digest!==candidate.digest)throw Error("Guarded candidate changed during use");
   return result;
  }finally{if(cut)cuts.delete(cut);}
 });
}
'''
change(marker,'\n'+new+marker)
if '--source' in sys.argv:sys.stdout.write(t)
else:Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/playground-candidate-integration.patch').write_text(''.join(difflib.unified_diff(s.splitlines(True),t.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p))))
