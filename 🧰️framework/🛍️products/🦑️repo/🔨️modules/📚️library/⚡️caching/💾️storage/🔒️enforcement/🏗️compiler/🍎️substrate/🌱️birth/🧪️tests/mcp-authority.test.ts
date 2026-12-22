import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import cases from "./mcp-authority.json";
import { createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { requireDarwinRustBirthAuthorityV1 } from "../🎟️authority.ts";
import { isMcpDarwinBirthCallerV1 } from "../🎟️mcp.ts";
import { rootDevMcpFreshCapabilitiesV1 } from "../../../../../../../🎛️commands/🛠️dev/🌱️birth/🟦️.ts";

test("finite MCP build needs exact original, roots and every issued producer", async () => {
 const root=resolve(import.meta.dirname,"../../../../../../../../../../../..");
 const issued=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:"prototype"}) as any;
 const db=new Database(":memory:");
 const oracle=db.query("SELECT ?1=?2 AND ?3=?4 AND ?5=1 AND ?6=1 AND ?7=1 AS ok");
 try { for(const row of cases) {
  const args=[...issued.arguments], selection=[...issued.selection], launches=issued.launches.map((x:string[])=>[...x]); let origin=root, buildMode=issued.buildMode;
  if(row.case==="invalid-mode")buildMode="nightly";
  if(row.case==="extra")args.push("--help");
  if(row.case==="foreign-root")origin=root+"-foreign";
  if(row.case==="wrong-selection")selection.push("extra");
  if(row.case==="missing-original")launches.splice(launches.findIndex((x:string[])=>JSON.stringify(x)===JSON.stringify(issued.arguments)),1);
  if(row.case==="missing-target")launches.splice(launches.findIndex((x:string[])=>x[1]==="run"&&x[2]==="@semio-tech/framework-os-mcp-rs:build:prototype"),1);
  if(row.case==="wrong-mode-target")launches.find((x:string[])=>x[2]==="@semio-tech/framework-os-mcp-rs:build:prototype")![2]="@semio-tech/framework-os-mcp-rs:build:release";
  if(row.case==="missing-generated")launches.splice(launches.findIndex((x:string[])=>x[2]==="@semio-tech/assets:build"),1);
  const same=JSON.stringify(args)===JSON.stringify(["repo","dev","mcp","build","os"]), original=launches.some((x:string[])=>JSON.stringify(x)===JSON.stringify(args));
  const producer=launches.some((x:string[])=>JSON.stringify(x)===JSON.stringify(["repo","run","@semio-tech/framework-os-mcp-rs:build:prototype","--output=stream"]));
  const generated=["@semio-tech/assets:build","@semio-tech/framework-schema:generate","@semio-tech/ui-styling-tokens:generate"].every(t=>launches.some((x:string[])=>JSON.stringify(x)===JSON.stringify(["repo","run",t,"--output=stream"])));
  const expected=Boolean((oracle.get(root,origin,JSON.stringify(args),JSON.stringify(selection),Number(same&&original&&buildMode==="prototype"),Number(producer),Number(generated)) as {ok:number}).ok);
  expect(expected,row.case).toBe(row.accepted);
  expect(isMcpDarwinBirthCallerV1({...issued,arguments:args,selection,launches,buildMode},root,origin),row.case).toBe(expected);
 } } finally { db.close(); }
});

 test("release finite birth and existing stdio retain their original selection contracts", async () => {
 const root=resolve(import.meta.dirname,"../../../../../../../../../../../..");
 const build=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:"release"}) as any;
 expect(isMcpDarwinBirthCallerV1(build,root,root)).toBe(true);
 expect(isMcpDarwinBirthCallerV1({...build,buildMode:"prototype"},root,root)).toBe(false);
 const args=["repo","dev","mcp","stdio","os","--folder","/workspace"];
 expect(isMcpDarwinBirthCallerV1({arguments:args,selection:args,launches:[args]},root,root)).toBe(true);
 expect(isMcpDarwinBirthCallerV1({arguments:[...args,"--help"],selection:[...args,"--help"],launches:[[...args,"--help"]]},root,root)).toBe(false);
});

 test.skipIf(process.platform!=="darwin")("real issued finite Original reaches Darwin authority", async () => {
 const root=resolve(import.meta.dirname,"../../../../../../../../../../../..");
 const capabilities=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:"prototype"});
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:mcp-finite-darwin",maximumElapsedMilliseconds:10000},capabilities!,Date.now());
 await withScriptProcessEnvelope(envelope,async original=>{
  const control=createIssuedResourceControlV1(original,"test:mcp-finite-darwin",0);
  expect(requireDarwinRustBirthAuthorityV1(original,control)).toBe(root);
 });
});

 test("finite model authority requires exact configured catalog descendant",async()=>{
 const root=resolve(import.meta.dirname,"../../../../../../../../../../../..");
 const prior=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:"prototype"}) as any;
 const args=["repo","dev","mcp","build","os","--model","note"],catalog=["repo","run","@semio-tech/s-dev-composition:generate:prototype","--output=stream"],launches=[...prior.launches,args,catalog];
 const model={...prior,arguments:args,selection:args,launches};
 expect(isMcpDarwinBirthCallerV1(model,root,root)).toBe(true);
 const held=[...args,"--source-digest","a".repeat(64)],heldModel={...model,arguments:held,selection:held,launches:[...launches,held]};
 expect(isMcpDarwinBirthCallerV1(heldModel,root,root)).toBe(true);
 expect(isMcpDarwinBirthCallerV1({...heldModel,selection:args},root,root)).toBe(false);
 expect(isMcpDarwinBirthCallerV1({...heldModel,launches:launches},root,root)).toBe(false);
 const detached=[...args,"--source-digest","../cut"];
 expect(isMcpDarwinBirthCallerV1({...model,arguments:detached,selection:detached,launches:[...launches,detached]},root,root)).toBe(false);
 expect(isMcpDarwinBirthCallerV1({...model,launches:launches.filter(x=>x!==catalog)},root,root)).toBe(false);
 expect(isMcpDarwinBirthCallerV1({...model,arguments:[...args,"--help"]},root,root)).toBe(false);
 expect(isMcpDarwinBirthCallerV1({...model,arguments:[...args.slice(0,-1),"../note"]},root,root)).toBe(false);
 });
