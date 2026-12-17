import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./storage-preflight.json" with {type:"json"};
import scopeCases from "./storage-scope.json" with {type:"json"};
import {readFileSync} from "node:fs";

test("the release module loads with its production compiler preflight", async () => {
 const release = await import("../🟦️.ts");
 expect(typeof release.prepareFrozenRepoReleaseCutV1).toBe("function");
});

for (const row of cases) test(row.name, async () => {
 const db = new Database(":memory:");
 const calls: string[] = [];
 try {
  const oracle = db.query("SELECT CASE ?1 WHEN 'lease' THEN 'storage' WHEN 'compiler' THEN 'storage,compiler' ELSE 'storage,compiler,ui,capture' END AS calls");
  const expected = oracle.get(row.failure) as {calls: string};
  const {prepareFrozenRepoReleaseCutV1} = await loadProductFunctionsV1(new URL("../🟦️.ts", import.meta.url), ["withReleaseLeaseNamespaceV1","prepareFrozenRepoReleaseCutV1"], {
   repoReleasePlacementV1: () => ({tail:"repo/Cargo.toml"}),
   withExistingRepositoryLeaseNamespaceV1: async (_workspace:unknown,_control:unknown,body:Function) => {calls.push("storage");return row.failure==="lease"?undefined:body("/lease");},
   withExistingRepositoryStrictCommandLeasesV1: async()=>undefined,
   preflightExistingRepositoryCompilerV1: async () => {
    calls.push("compiler");
    if(row.failure==="compiler")throw Error("Case-sensitive compiler backing required");
   },
   priorRepoReleaseForSourceVerificationV1: () => undefined,
   projectRepoUiRustInputsV1: () => ({}),
   publishRepoUiRustInputsV1: () => calls.push("ui"),
   captureFrozenRepoReleaseSourceV1: async () => {
    calls.push("capture");
    return "retained";
   },
  });
  const result = prepareFrozenRepoReleaseCutV1({workspace:"checkout",invocation:{},control:{}});
  if (row.failure==="lease") await expect(result).rejects.toThrow("Existing repository lease namespace required");
  else if (row.failure==="compiler") await expect(result).rejects.toThrow("Case-sensitive compiler backing required");
  else expect(await result).toBe("retained");
  expect(calls).toEqual(expected.calls.split(","));
 } finally { db.close(); }
});

test("release holds exactly one existing namespace and fails closed before work",async()=>{const db=new Database(":memory:");try{for(const row of scopeCases){let active="",calls=0;const {withReleaseLeaseNamespaceV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["withReleaseLeaseNamespaceV1"],{withExistingRepositoryLeaseNamespaceV1:async(_:unknown,__:unknown,body:Function)=>{if(!row.ambient)return undefined;active="ambient";try{return await body("/leases");}finally{active="";}},withExistingRepositoryStrictCommandLeasesV1:async(_:unknown,__:unknown,___:unknown,body:Function)=>{if(!row.strict)return undefined;active="strict";try{return await body();}finally{active="";}}});const oracle=db.query("select case when ?1 then 'ambient' when ?2 then 'strict' else 'refused' end expected").get(Number(row.ambient),Number(row.strict)) as {expected:string};let seen="refused";try{await withReleaseLeaseNamespaceV1("/repo",{}, {},async()=>{calls++;seen=active;});}catch(error){expect(String(error)).toContain("Existing repository lease namespace required");}expect(seen,row.name).toBe(oracle.expected);expect(seen).toBe(row.expected);expect(calls).toBe(row.expected==="refused"?0:1);}}finally{db.close();}});

test("release keeps namespace through publication and cut preparation",()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function buildFrozenRepoReleaseV1"),end=source.indexOf("async function produceFrozenRepoReleaseV1",start),body=source.slice(start,end);expect(body).toContain("withReleaseLeaseNamespaceV1(workspace,invocation,control,async()=>");expect(body.indexOf("produceFrozenRepoReleaseV1")).toBeGreaterThan(body.indexOf("withReleaseLeaseNamespaceV1"));});
