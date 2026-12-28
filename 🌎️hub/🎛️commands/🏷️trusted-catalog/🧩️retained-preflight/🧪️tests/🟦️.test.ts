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
  rows.set("b/codecs.json", hash);
  const resolvedPorts = {
   ...ports,
   trustedBootstrapResolveLinkedPackagesV1: (root: string, selection: typeof selected) => {
    expect(sourceHeld).toBe(true);
    expect(root).toBe("/cut");
    return selection.map(spec => ({ ...spec, linkedCodecRegistry: spec.pluginId === "b" ? "b/codecs.json" : null }));
   },
   trustedBootstrapReadRegular: (path: string) => {
    if (!path.endsWith("codecs.json")) return ports.trustedBootstrapReadRegular(path);
    expect(sourceHeld).toBe(true);
    events.push("read-linked-codecs");
    return row.fault === "changed-codecs" ? Buffer.from("changed") : Buffer.from(bytes);
   },
  };
  const run = new Function(...Object.keys(resolvedPorts), code+";return withRetainedPreflightModelsV1;")(...Object.values(resolvedPorts));
  let failure: unknown;
  try { await run("/workspace", {}, {signal}, selected, "/cut"); } catch (error) { failure = error; }
  const accepted = failure === undefined;
  expect(accepted).toBe(oracle);
  expect(held).toEqual([]);
  expect(sourceHeld || claimHeld).toBe(false);
  if (row.fault === "changed-codecs") {
   expect(failure).toEqual(Error("Retained preflight source differs from its snapshot"));
   expect(events).not.toContain("claim-open");
  }
  if (accepted) {
   expect(maximumHeld).toBe(2);
   expect(events.filter(event => event === "read-linked-codecs")).toHaveLength(3);
   expect(events.indexOf("model-close:b")).toBeLessThan(events.indexOf("model-close:a"));
   expect(events.indexOf("model-close:a")).toBeLessThan(events.indexOf("claim-close"));
  }
 }
 db.close();
 expect(code.includes("withExistingCheckoutSnapshotV1")).toBe(true);expect(code.includes("withPreparedRetainedComponentClaimV1")).toBe(true);expect(code.includes("withComponentModelV1")).toBe(true);expect(code.includes("await model.recheck()")).toBe(true);
});

test("deployed preflight accepts only its optional package selection", () => {
 const source = read("../../🟦️.ts");
 const tree = ts.createSourceFile("command.ts", source, ts.ScriptTarget.Latest, true);
 const parser = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "trustedCatalogPackagesArgument");
 expect(parser).toBeDefined();
 if (!parser) throw Error("Actual package selector required");
 const code = ts.transpileModule(parser.getText(tree), { compilerOptions: { target: ts.ScriptTarget.ESNext } }).outputText;
 const run = new Function("TRUSTED_BOOTSTRAP_DEFAULT_PACKAGES", "trustedBootstrapSelectPackages", code + ";return trustedCatalogPackagesArgument;")("default", (list: string) => list.split(","));
 expect(run([], "trusted-catalog-preflight")).toEqual(["default"]);
 expect(run(["--packages", "stdio,stdio-text"], "trusted-catalog-preflight")).toEqual(["stdio", "stdio-text"]);
 for (const args of [["--packages"], ["--snapshot-root", "/cut"], ["--packages", "stdio", "--snapshot-root", "/cut"]]) {
  expect(() => run(args, "trusted-catalog-preflight")).toThrow("usage: trusted-catalog-preflight");
 }
});
