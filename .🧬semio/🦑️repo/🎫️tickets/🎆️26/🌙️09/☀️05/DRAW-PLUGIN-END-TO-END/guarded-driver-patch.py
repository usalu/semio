from pathlib import Path
import difflib,subprocess,sys
T=Path(__file__).parent
p=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts')
d=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts')
base=p.read_text();code=subprocess.check_output([sys.executable,str(T/'stage-playground-pinned-generation-dec12.py'),'playground'],text=True);driver=d.read_text();new=driver

def replace(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b,1)
code=replace(code,'argv:readonly string[];retained:boolean}', 'argv:readonly string[];retained:boolean;guarded?:boolean}')
code=replace(code,'retained:!held&&digest!==undefined}', 'retained:!held&&digest!==undefined,guarded:held!==undefined}')
code=replace(code,'!isRetainedPlaygroundSourceCutV1(invocation,cut)||overlay.sourceDigest', '!(isRetainedPlaygroundSourceCutV1(invocation,cut)||cuts.get(cut)?.guarded===true)||overlay.sourceDigest')
code=replace(code,'function requirePlaygroundCutRequestV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[]):void{','function requirePlaygroundCutRequestV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[],guarded:boolean=false):void{')
code=replace(code,' if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-react-playground-source-cut-request-required");', ' if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-react-playground-source-cut-request-required");\n if(request.guardedStage&&!guarded)throw Error("Guarded playground execution is not yet available");')
start=code.index('export async function withOwnedPlaygroundStageV1');end=code.index('/** 📸️ Retains one observed',start)
part=code[start:end];part=replace(part,'requirePlaygroundCutRequestV1(workspace,invocation,argv);','requirePlaygroundCutRequestV1(workspace,invocation,argv,true);');code=code[:start]+part+code[end:]
start=code.index('export function requireOwnedPlaygroundStageV1');end=code.index('/** 🧷️ Retains one workspace',start)
part=code[start:end];part=replace(part,'requirePlaygroundCutRequestV1(workspace,invocation,argv);','requirePlaygroundCutRequestV1(workspace,invocation,argv,true);');code=code[:start]+part+code[end:]
marker='\n/** 🪟️ Borrows the explicitly requested immutable cut'
insert='''
/** 🧷️ Holds a pinned guarded candidate and its private preparation overlay. */
export async function withGuardedPlaygroundPreparationOverlayV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,body:(cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv,true);
 requireIssuedResourceControlInvocationV1(control,invocation);
 const request=rootDevPlaygroundRequestV1(argv),stage=request?.guardedStage;
 if(!stage||request.sourceCutDigest||request.sourceCutComponent||typeof body!=="function")throw Error("Pinned guarded playground request required");
 return withOwnedPlaygroundStageV1(workspace,invocation,argv,control,{root:workspace,directory:stage.directory,digest:stage.digest},async token=>{
  const edits=heldStages.get(token)!.entries,excluded=new Set(checkoutSnapshotProtocolV1().excludeRootEntries),entries=playgroundSourceEntriesV1(await readdir(workspace),excluded);
  return withGuardedCheckoutEditsV1({workspace,entries,omitGeneratedOutputLinks:true,signal:control.signal},control,edits,async candidate=>{
   requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,token);
   const cut=await captureOwnedPlaygroundSourceCutV1(workspace,invocation,argv,control,candidate.digest,undefined,true,candidate);
   try{return await withOwnedPlaygroundSourceOverlayV1(invocation,cut,control,async(overlay,phase)=>{
    await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,phase);
    const result=await body(cut,overlay,phase);
    await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,phase);
    const verified=await verifyCheckoutSnapshotV1(candidate.root,{signal:phase.signal,strictLinks:true,immutableFiles:true});
    if(!verified.ok||verified.extra.length||verified.digest!==candidate.digest)throw Error("Guarded candidate changed during preparation");
    requireOwnedPlaygroundStageV1(workspace,invocation,argv,phase,token);return result;
   });}finally{cuts.delete(cut);}
  });
 });
}
'''
code=replace(code,marker,'\n'+insert+marker)
new=replace(new,'withOwnedPlaygroundPreparedCutV1,preflightOwnedPlaygroundSourceOverlayV1','withGuardedPlaygroundPreparationOverlayV1,withOwnedPlaygroundPreparedCutV1,preflightOwnedPlaygroundSourceOverlayV1')
new=replace(new,'if(!preparedBootCompleteV1(request.variant,outcome.failed.length)){', 'if(request.guardedStage&&(request.variant==="s"||request.variant==="draw")&&selection.size===1&&selection.has("draw")&&outcome.failed.length)throw Error("Complete guarded Draw browser driver required");if(!preparedBootCompleteV1(request.variant,outcome.failed.length)){')
new=replace(new,'  await publishPreparedFontArtifactV1(workspace,invocation,cutControl,proof);','''  if(request.guardedStage&&(request.variant==="s"||request.variant==="draw")&&!bootSelections.some(selection=>selection.size===1&&selection.has("draw"))){
   const draw=await buildComponentClosureV1(workspace,new Set(["draw"]),{facet:"browser",invocation,control:cutControl,network:repositoryCargoNetworkV1(invocation,workspace),preparedCut:proof,...selectedEmitterPin===undefined?{}:{emitterPin:selectedEmitterPin}});
   if(draw.failed.length)throw Error("Complete guarded Draw browser driver required");
  }
  await publishPreparedFontArtifactV1(workspace,invocation,cutControl,proof);''')
new=replace(new,'  if(request.sourceCutDigest)return await withRetainedPlaygroundPreparationOverlayV1(workspace,invocation,argv,async(cut,overlay,cutControl)=>{','  const heldWorker=async(cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,cutControl:ResourceLeaseControl)=>{')
new=replace(new,'   await launch(cut,cutControl,proof,catalogRelative,selected,overlay);\n  });','''   await launch(cut,cutControl,proof,catalogRelative,selected,overlay);
  };
  if(request.guardedStage)return await withGuardedPlaygroundPreparationOverlayV1(workspace,invocation,argv,control,heldWorker);
  if(request.sourceCutDigest)return await withRetainedPlaygroundPreparationOverlayV1(workspace,invocation,argv,heldWorker);''')
if '--owner' in sys.argv:sys.stdout.write(code)
elif '--driver' in sys.argv:sys.stdout.write(new)
else:(T/'guarded-driver-routing.patch').write_text(''.join(''.join(difflib.unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+str(f),tofile='b/'+str(f))) for f,a,b in [(p,base,code),(d,driver,new)]))
