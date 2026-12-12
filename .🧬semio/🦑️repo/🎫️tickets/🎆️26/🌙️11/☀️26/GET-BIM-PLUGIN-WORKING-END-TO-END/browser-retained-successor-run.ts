import {createHash,randomBytes} from "node:crypto";
import {isAbsolute,join,relative,sep} from "node:path";
import {currentAgentSessionV1} from "__SESSION__";
import {readProcessStartV1} from "__IDENTITY__";
import {readServeInstanceLeaseV1,serveInstanceLayoutV1,allocateServeInstancePortV1} from "__INSTANCE__";
import {playgroundComponentClosureV1} from "__COMPONENTS__";
import {runtimeCatalogBuildInventoryV1} from "__CATALOG__";
import {withRetainedSourceCutPreparationOverlayV1,withOwnedPlaygroundOverlayChildV1,recheckRetainedPlaygroundPreparationOverlayV1} from "__CUT__";
import {withRetainedBrowserSourceV1} from "__SOURCE__";
import {withRetainedBrowserCompletionsV1} from "__COMPLETION__";
import {withRetainedComponentDemandV1} from "__DEMAND__";
import {withRetainedBrowserHostLaunchV1} from "__HOST__";
import {rootDevPlaygroundRequestV1} from "__REQUEST__";
import {retainedPlaygroundCatalogRootV1} from "__CATALOG_OWNER__";
import type {ScriptInvocation} from "__ROUTING__";

/** 🚀️ Holds an exact retained successor independently, reporting ready only after its authenticated ACK. */
export async function runRetainedBrowserSuccessorV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[],digest:string,ready:(identity:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>)=>Promise<void>):Promise<void>{
 const request=rootDevPlaygroundRequestV1(argv);
 if(!request?.sourceCut||!request.serveExisting||request.sourceCutDigest!==digest||request.renderer!=="react"||request.profile!=="prototype"||typeof ready!=="function")throw Error("Exact retained prototype browser request required");
 const oldOwner=currentAgentSessionV1().id,sourceCut={version:1 as const,sourceDigest:digest},oldLayout=serveInstanceLayoutV1(workspace,oldOwner,request.variant,"prototype",sourceCut),old=readServeInstanceLeaseV1(oldLayout);
 if(!old||old.owner!==oldOwner||old.variant!==request.variant||old.profile!=="prototype"||old.state!=="serving")throw Error("Live owned original browser required");
 const started=readProcessStartV1(old.pid);if(typeof started!=="number"||started<=0)throw Error("Readable original process identity required");
 const owner="s:"+createHash("sha256").update(oldOwner).update(randomBytes(32)).digest("hex"),port=await allocateServeInstancePortV1();if(port===old.port)throw Error("Distinct successor port required");
 const original={pid:old.pid,sourceDigest:digest,owner:old.owner,port:old.port},previousCatalog=process.env.SEMIO_PLUGIN_CATALOG;
 try{await withRetainedSourceCutPreparationOverlayV1(workspace,invocation,argv,digest,async(cut,overlay,control)=>{
 const catalog=await retainedPlaygroundCatalogRootV1(cut.sourceRoot),local=relative(cut.sourceRoot,catalog);if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep))throw Error("Exact retained catalog required");
 process.env.SEMIO_PLUGIN_CATALOG=catalog;
 const boot=playgroundComponentClosureV1(request.variant,"boot"),full=playgroundComponentClosureV1(request.variant,"full"),inventory=runtimeCatalogBuildInventoryV1(),entries=[...inventory.plugins,...inventory.extensions];
 if(!boot.size||[...boot].some(id=>!full.has(id)))throw Error("Exact retained browser closure required");
 const rows=[...boot].map(id=>{const matches=entries.filter(row=>row.pluginId===id);if(matches.length!==1||!matches[0]!.directoryName)throw Error("Unique boot component declaration required");return {pluginId:id,cratePath:matches[0]!.cratePath,directoryName:matches[0]!.directoryName};}),lazy=[...full].filter(id=>!boot.has(id));
 await withRetainedBrowserSourceV1(workspace,invocation,control,cut,overlay,[...full],source=>withRetainedBrowserCompletionsV1(workspace,invocation,control,source,rows,(_group,recheckGroup)=>withRetainedBrowserHostLaunchV1(workspace,argv,invocation,control,source,rows,process.env,host=>withRetainedComponentDemandV1(invocation,source,control,lazy,process.env,async channel=>{
  const recheck=async()=>{await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);await recheckGroup();const current=readServeInstanceLeaseV1(oldLayout),birth=readProcessStartV1(old.pid);if(!current||JSON.stringify(current)!==JSON.stringify(old)||birth!==started)throw Error("Original browser lease or process identity changed");};
  process.env.SEMIO_PLUGIN_CATALOG=join(overlay.root,local);
  try{return await withOwnedPlaygroundOverlayChildV1(invocation,cut,overlay,control,{sinks:{stdout:process.stdout,stderr:process.stderr},successor:{original,owner,port,host,recheck,acknowledged:ready}},{kind:"retained",proof:source,channel});}finally{process.env.SEMIO_PLUGIN_CATALOG=catalog;}
 }))));
 });}finally{if(previousCatalog===undefined)delete process.env.SEMIO_PLUGIN_CATALOG;else process.env.SEMIO_PLUGIN_CATALOG=previousCatalog;}
}

