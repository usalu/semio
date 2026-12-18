import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️cases.json";
import casesSchema from "./🧬️cases.json";
import policy from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json";
import {pinnedReleaseRefusalsV1,liveReleaseSelectionAcceptedV1,type PinnedReleaseObservedV1} from "./🟦️.ts";

test("CAD ingress requires one pinned release root and preserves project grammar",()=>{
  using db=new Database(":memory:");
  const validate=new Ajv({strict:false}).compile(policy.definitions.Table.properties.project);
  expect(new Ajv({strict:true}).validate(casesSchema,cases)).toBe(true);
  for(const row of cases.projects)expect(validate(row.value)).toBe(row.valid);
  const oracle=db.query("select ?1='release' and coalesce(?2,'on') not in ('off','0','false') and ?3=1 and ?4=?5 and ?4=?6 and ?4=?7 as accepted");
  for(const row of cases.contexts){
    const sql=oracle.get(row.mode,row.snapshot,Number(row.marker),...row.roots) as {accepted:number};
    expect(Boolean(sql.accepted)).toBe(row.valid);
    const observed={role:"build-orchestration",selection:["nx","run","os-hub-ts:test-authenticated-cad"],buildMode:row.mode,snapshotMode:row.snapshot??undefined,snapshotMarker:row.marker,roots:row.roots as unknown as PinnedReleaseObservedV1["roots"],gate:"1"};
    expect(pinnedReleaseRefusalsV1(observed).length===0).toBe(row.valid);
  }
});

test("the authored release target requests a protected snapshot and its artifact producers",async()=>{
  const {snapshotSourcePlanV1}=await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts");
  const {default:project}=await import("../../../../🌎️hub/📦️packages/🟦️typescript/📋️project.json");
  const operation=["run","os-hub-ts:test-authenticated-cad","--configuration=release"];
  expect(snapshotSourcePlanV1({root:process.cwd(),operation})).toMatchObject({kind:"snapshot",roots:["🌎️hub"],outputs:[]});
  expect(project.targets["test-authenticated-cad"].dependsOn).toEqual([
    "semio-os-infinite:fonts",
    {projects:["@semio-tech/os-plugin-native-transpile-rs"],target:"build",params:"forward"},
  ]);
});

test("the actual release target owns live Hub acceptance",async()=>{
  const root=process.cwd();
  const base="../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
  const {createBuildBootstrapCapabilitiesV1}=await import(base+"📥️caller/📤️child/🟦️.ts");
  const {projectOwnedNxProcessEnvelopeV1}=await import(base+"🔧️tools/🧶️nx/📨️envelope/🟦️.ts");
  const {createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("@semio-tech/process/routing");
  const {readNativeCallerAuthorityV1}=await import("@semio-tech/repo-lib/artifacts");
  const project=(await import("../../../../🌎️hub/📦️packages/🟦️typescript/📋️project.json")).default;
  const selection=["run","os-hub-ts:test-authenticated-cad","--configuration=release"];
  const environment={...process.env,SEMIO_BUILD_MODE:"release",SEMIO_BUILD_TOOL:"nx"};
  delete environment.SEMIO_SCRIPT_CAPABILITIES;
  const capabilities=await createBuildBootstrapCapabilitiesV1(root,selection,environment);
  expect(project.targets["test-authenticated-cad"]).toMatchObject({executor:"repo:script",cache:false,options:{cwd:"🌎️hub/🧪️testing/🎛️run/🚪️acceptance",command:"repo ./📜️script.ts test authenticated-cad"}});
  expect(capabilities.selection).toEqual(["repo",...selection]);
  expect(liveReleaseSelectionAcceptedV1(capabilities.selection)).toBe(true);
  const declaredNx=capabilities.launches.find(launch=>launch[0]==="nx");
  expect(declaredNx).toEqual(["nx",...selection]);
  const original=createScriptProcessEnvelope({version:1,owner:"hub-cad-acceptance-law",maximumElapsedMilliseconds:30_000},capabilities,Date.now());
  await withScriptProcessEnvelope(original,async invocation=>{
    const child=projectOwnedNxProcessEnvelopeV1(root,invocation,declaredNx!.slice(1));
    const authority=readNativeCallerAuthorityV1(child.capabilities);
    expect(authority.role).toBe("build-orchestration");
    expect("selection" in authority.original&&liveReleaseSelectionAcceptedV1(authority.original.selection)).toBe(true);
  });
  expect(capabilities.buildMode).toBe("release");
  expect(capabilities.workspaceRoot).toBe(root);
  expect(capabilities.codeRoot).toBe(root);
  expect(policy.definitions.Table.properties.project.pattern).toBeDefined();
});

test("isolated file suites have no live Hub acceptance launcher",async()=>{
  const routes=(await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json")).default;
  expect(routes.tables.some(row=>row.root==="🌎️hub/🧪️testing/🎛️run/🚪️acceptance")).toBe(false);
});

test("the release owner accepts only its exact normalized target",()=>{
  const db=new Database(":memory:");
  try {
    const oracle=db.query(`with selection as (select key,value from json_each(?1)),
      arguments as (select value from selection where key >= 3),
      parallel as (select substr(value,12) as jobs from arguments where substr(value,1,11)='--parallel=')
      select json_extract(?1,'$[0]') in ('repo','nx') and json_extract(?1,'$[1]')='run'
      and json_extract(?1,'$[2]')='os-hub-ts:test-authenticated-cad'
      and (select count(*)=count(distinct value) from arguments)
      and (select count(*)<=1 from parallel)
      and not exists(select 1 from arguments where value!='--configuration=release' and substr(value,1,11)!='--parallel=')
      and not exists(select 1 from parallel where json_extract(?1,'$[0]')!='nx' or jobs not glob '[1-9]*' or jobs glob '*[^0-9]*') as accepted`);
    for(const row of cases.selections){
      const result=oracle.get(JSON.stringify(row.args)) as {accepted:number};
      expect(Boolean(result.accepted)).toBe(row.valid);
      expect(liveReleaseSelectionAcceptedV1(row.args)).toBe(row.valid);
    }
  } finally {db.close();}
});

test("held receipt belongs to the issued original and exact declared marker", async()=>{
 const {heldReceiptBindingV1}=await import("./🟦️.ts"),rows=(await import("./🔣️held.json")).default;
 expect(new Ajv({strict:true}).validate((await import("./🧬️held.json")).default,rows)).toBe(true);using db=new Database(":memory:");const oracle=db.query("select ?1=?2 and ?3=?4 and ?5=?6 and ?7=1 as accepted");
 for(const row of rows){const expected=Boolean((oracle.get(row.marker,row.digest,row.receipt,row.declared,row.original,row.origin,Number(row.consistent)) as {accepted:number}).accepted);expect(expected).toBe(row.accepted);expect(heldReceiptBindingV1(row)).toBe(expected);}
});

test("private checkout binds to the held source, not its different live origin",async()=>{
 const {mkdtempSync,mkdirSync,realpathSync,writeFileSync,readFileSync,rmSync}=await import("node:fs"),{join}=await import("node:path"),{withCheckoutSnapshotV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1}=await import("../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Actual test output required");const base=realpathSync(mkdtempSync(join(output,"hub-cut-"))),live=join(base,"live"),held=join(base,"held"),state=join(base,"state");for(const path of [live,held,state])mkdirSync(path);writeFileSync(join(live,"source"),"live");writeFileSync(join(held,"source"),"held");
 const request={workspace:held,state,entries:["source"],retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(base,"cache")}};using db=new Database(":memory:");
 try{await withCheckoutSnapshotV1(request,async cut=>{expect(cut.origin).toBe(held);expect(readFileSync(join(cut.root,"source"),"utf8")).toBe("held");expect((await requireCheckoutSnapshotRootV1(cut.root,held)).digest).toBe(cut.digest);await expect(requireCheckoutSnapshotRootV1(cut.root,live)).rejects.toThrow();expect((await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true,immutableFiles:true})).ok).toBe(true);expect((db.query("select ?1=?2 and ?3<>?2 as exact").get(cut.origin,held,live) as {exact:number}).exact).toBe(1);});}finally{rmSync(base,{recursive:true,force:true});}
});
