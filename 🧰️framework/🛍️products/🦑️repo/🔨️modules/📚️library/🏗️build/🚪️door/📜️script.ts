import {readFileSync,realpathSync} from "node:fs";

/** 🏁️ Tells whether this file is the process entry point; the door cannot import the runtime seam without leaving its startup module budget, so it compares the real paths itself, exactly as the seam does for every other module. */
const mainEntryV1=():boolean=>{const entry=process.argv[1];if(entry===undefined||entry==="")return false;try{const canonical=(path:string):string=>process.platform==="win32"?realpathSync(path).toLowerCase():realpathSync(path);return canonical(entry)===canonical(import.meta.filename);}catch{return false;}};

if(mainEntryV1()){
 {const{findBuildDoorRootV1}=await import("./🟦️.ts");
  try{
   const root=findBuildDoorRootV1(import.meta.dirname);
   const origin=(await import("../📸️snapshot/🧷️origin/🟨️.mjs")).snapshotOriginOfRootV1(root);
   const healed=await(await import("./🧯️dependency-heal/🟨️.mjs")).healDependencyTreeV1(root,{bootstrapRoot:origin?.liveRoot});
   if(healed.directory)(await import("./🧯️dependency-heal/🩹️repair/🟨️.mjs")).registerDependencyHealResolverV1(healed.directory,(healed.packages??[]).map(spec=>spec.slice(0,spec.lastIndexOf("@"))));
  }
  catch(error){process.stderr.write(`${(error as Error).message}\n`);process.exit((error as{code?:string}).code==="cancelled"?130:1);}}
 {const state=await import("../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),{findBuildDoorRootV1}=await import("./🟦️.ts"),root=findBuildDoorRootV1(import.meta.dirname);
  if(process.platform==="darwin"&&state.machineStateProtectedV1(root)){
   const{gateConsentBlockedV1}=await import("../🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs"),gated=await gateConsentBlockedV1(root,{door:"cli",commandTree:true,environment:process.env});
   if(gated.fault!==undefined){process.stderr.write(`${gated.fault.en} ${gated.fault.userStep.en}\n${gated.fault.de} ${gated.fault.userStep.de}\n`);process.exit(gated.fault.exit);}
   const[{registerConsentStallDefaultV1},{nativeConsentCheckV1}]=await Promise.all([import("../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts"),import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🔐️consent/🟦️.ts")]);
   registerConsentStallDefaultV1(cwd=>cwd===root||cwd.startsWith(root+"/")?{root,check:nativeConsentCheckV1(root)}:undefined);
  }
  (await import("../📸️snapshot/🧷️origin/🟨️.mjs")).snapshotAdoptOriginV1(root,process.env);
  const placement=(()=>{try{return JSON.parse(readFileSync(new URL("../../⚡️caching/🔣️policy.json",import.meta.url),"utf8")).storage?.placement as string|undefined;}catch{return undefined;}})();
  const resolved=await state.machineStateResolveV1(root,{placement});
  if(resolved.directory!==undefined)try{(await import("../🧹️cache-gc/🧟️orphan-state-roots/🏷️record/🟦️.ts")).recordMachineStateCheckoutV1(resolved.directory,root);}catch{}
  if(resolved.notice!==undefined)process.stderr.write(resolved.notice+"\n");
  if(resolved.failure!==undefined){process.stderr.write(resolved.failure+"\n");process.exit(1);}}
 if(process.env.SEMIO_RUN_DIRECTORY!==undefined){const{teeRunOutputV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧵️tee/🟦️.ts");teeRunOutputV1(process.env);}
 const argv=process.argv.slice(2);
 const status=argv.includes("service")&&argv.includes("host")&&argv.includes("status")?(await import("./🔭️status/🟦️.ts")).preSealHostStatusV1(argv,process.env):undefined;
 const mesh=!status&&argv.includes("fleet")&&argv.includes("mesh")?(await import("./🕸️mesh/🟦️.ts")).preSealMeshV1(argv,process.env):undefined;
 if(mesh)process.exitCode=await(await import("../🚢️fleet-status/🕸️mesh/⌨️command/🟦️.ts")).runFleetMeshCliV1(mesh,process.env);
 else if(status){const{findBuildDoorRootV1}=await import("./🟦️.ts"),{runReadOnlyHostStatusV1}=await import("../🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs");process.exitCode=await runReadOnlyHostStatusV1({root:findBuildDoorRootV1(import.meta.dirname),args:status.args,languages:[status.language,...["en","de"].filter(language=>language!==status.language)]});}
 else{
  let sealed;
  try{sealed=await Promise.all([import("../🏛️sealed/🟦️.ts"),import("../🏛️sealed/🚦️trampoline/🟦️.ts")]);}
  catch(error){if(process.env.SEMIO_HOST_SEAL!==undefined){process.stderr.write(`${(error as Error).message}\n`);process.exitCode=1;}else{const{findBuildDoorRootV1}=await import("./🟦️.ts");process.exitCode=await(await import("../🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs")).runStoredGenerationV1({root:findBuildDoorRootV1(import.meta.dirname),argv,environment:process.env,error});}}
  if(sealed){try{const{withHostSealV1}=await import("./🔏️host-seal/🟦️.ts");await withHostSealV1(sealed[0].findSealedRootV1(import.meta.dirname),process.env,environment=>sealed[1].startImplementationV1(sealed[0].findSealedRootV1(import.meta.dirname),argv,environment));}catch(error){process.stderr.write(`${(error as Error).message}\n`);process.exitCode=1;}}
 }
}
