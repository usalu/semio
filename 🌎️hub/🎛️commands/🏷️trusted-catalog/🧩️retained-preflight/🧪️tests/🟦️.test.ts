import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {isAbsolute,join,relative,sep} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import schema from "../🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
test("retained preflight holds source, claim and every model until the exact selection is checked",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=read("../🟦️.ts"),tree=ts.createSourceFile("preflight.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRetainedPreflightModelsV1");
 expect(fn).toBeDefined();if(!fn)throw Error("Actual preflight owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 const selected=["a","b"].map(id=>({pluginId:id,cargoPackage:"cargo-"+id,componentPackageId:"semio:"+id})),signal=new AbortController().signal,digest="a".repeat(64),bytes=Buffer.from("descriptor"),hash=createHash("sha256").update(bytes).digest("hex");
 for(const row of cases){
  const oracle=Object.values(db.query("select ? = ?").get(row.fault,"none")!)[0]===1;expect(oracle).toBe(row.accepted);const events:string[]=[],held:string[]=[],controls:any[]=[],phase={signal},claim={};let maximumHeld=0,sourceHeld=false,claimHeld=false;
  const targets=selected.map(spec=>({pluginId:spec.pluginId,packageName:spec.cargoPackage,packageId:row.fault==="foreign-owner"&&spec.pluginId==="b"?"semio:foreign":spec.componentPackageId,manifestPath:"/cut/"+spec.pluginId+"/Cargo.toml",ownerRoot:"/cut/"+spec.pluginId,cratePath:spec.pluginId}));
  const rows=new Map([["✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json",hash],...targets.flatMap(target=>[[target.pluginId+"/Cargo.toml",hash],[target.pluginId+"/descriptor",hash],[target.pluginId+"/🔣️.json",hash]])]);
  const ports={createHash,isAbsolute,join,relative,sep,Buffer,DESCRIPTOR_PACK_FILENAME:"descriptor",DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES:1024,SHIPPED_COMPONENT_MAX_BYTES:1024,requireIssuedResourceControlInvocationV1:()=>{if(row.fault==="wrong-original")throw Error("foreign Original");},checkResourceLeaseControl:()=>{if(row.fault==="cancelled")throw Error("cancelled");},trustedBootstrapPreflightSelectionV1:()=>{},trustedBootstrapPreflightDescriptorsV1:()=>{},trustedBootstrapCommittedClaimsV1:()=>selected.map(spec=>({spec,cratePath:spec.pluginId,claims:{identity:{version:"1"}}})),componentStageTargetsV1:()=>targets,readCheckoutSnapshotRowsV1:async()=>rows,trustedBootstrapReadRegular:(path:string)=>row.fault==="changed-descriptor"&&path.endsWith("/descriptor")?Buffer.from("changed"):Buffer.from(bytes),browserActorImportAdmissionV1:()=>({refused:row.fault==="denied-import"?["forbidden"]:[]}),readArtifactBytesV1:async(path:string)=>row.fault==="different-model"&&path==="descriptor"?Buffer.from("foreign"):Buffer.from(bytes),withExistingCheckoutSnapshotV1:async(_w:unknown,_root:unknown,_s:unknown,body:Function)=>{sourceHeld=true;events.push("source-open");try{return await body({root:"/cut",digest});}finally{sourceHeld=false;events.push("source-close");}},withPreparedRetainedComponentClaimV1:async(_w:unknown,_i:unknown,source:any,ids:Set<string>,body:Function)=>{expect(sourceHeld).toBe(true);expect(source).toEqual({sourceRoot:"/cut",sourceDigest:digest});expect([...ids]).toEqual(["a","b"]);claimHeld=true;events.push("claim-open");try{return await body(claim,phase);}finally{claimHeld=false;events.push("claim-close");}},withComponentModelV1:async(_w:unknown,_i:unknown,intent:any,control:unknown,body:Function,actual:unknown)=>{expect(sourceHeld&&claimHeld&&actual===claim).toBe(true);expect(control).toBe(controls.at(-1)??phase);if(row.fault==="missing-model"&&intent.pluginId==="b"||row.fault==="wrong-cut")throw Error("unavailable or foreign model");held.push(intent.pluginId);const child={signal,parent:control};controls.push(child);maximumHeld=Math.max(maximumHeld,held.length);events.push("model-open:"+intent.pluginId);try{return await body({receipt:{packageId:"semio:"+intent.pluginId},pair:{version:row.fault==="different-version"?"2":"1"},descriptorPack:"descriptor",component:"component",control:child,recheck:async()=>{if(!sourceHeld||!claimHeld||!held.includes(intent.pluginId)||row.fault==="changed-held-model"&&held.length===2)throw Error("expired or changed model");events.push("recheck:"+intent.pluginId);}});}finally{controls.pop();held.pop();events.push("model-close:"+intent.pluginId);}}};
  const run=new Function(...Object.keys(ports),code+";return withRetainedPreflightModelsV1;")(...Object.values(ports));let accepted=true;try{await run("/workspace",{}, {signal},selected,"/cut");}catch{accepted=false;}expect(accepted).toBe(oracle);expect(held).toEqual([]);expect(sourceHeld||claimHeld).toBe(false);if(accepted){expect(maximumHeld).toBe(2);expect(events.indexOf("model-close:b")).toBeLessThan(events.indexOf("model-close:a"));expect(events.indexOf("model-close:a")).toBeLessThan(events.indexOf("claim-close"));}
 }
 db.close();
 expect(code.includes("withExistingCheckoutSnapshotV1")).toBe(true);expect(code.includes("withPreparedRetainedComponentClaimV1")).toBe(true);expect(code.includes("withComponentModelV1")).toBe(true);expect(code.includes("await model.recheck()")).toBe(true);
});

test("preflight ingress needs one explicit managed snapshot selector",()=>{
 const source=read("../../🟦️.ts"),tree=ts.createSourceFile("command.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="trustedCatalogPreflightArgumentsV1");
 expect(fn).toBeDefined();if(!fn)throw Error("Actual snapshot selector required");const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
 const run=new Function("isAbsolute","trustedCatalogPackagesArgument",code+";return trustedCatalogPreflightArgumentsV1;")(isAbsolute,(args:string[])=>{if(args.length&&!(args.length===2&&args[0]==="--packages"))throw Error("invalid packages");return args;});
 expect(run(["--snapshot-root","/cut"])).toEqual({snapshotRoot:"/cut",selection:[]});
 expect(run(["--packages","sourcing","--snapshot-root","/cut"])).toEqual({snapshotRoot:"/cut",selection:["--packages","sourcing"]});
 for(const row of [[],["--snapshot-root","relative"],["--snapshot-root","/a","--snapshot-root","/b"],["--snapshot-root"],["--bad","x","--snapshot-root","/cut"]])expect(()=>run(row)).toThrow();
});
