import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️cases.json";
import casesSchema from "./🧬️cases.json";
import policy from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json";
import {liveRootAcceptedV1,liveReleaseSelectionAcceptedV1} from "./🟦️.ts";

test("live CAD ingress preserves the actual root and project grammar",()=>{const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(policy.definitions.Table.properties.project);try{expect(new Ajv({strict:true}).validate(casesSchema,cases)).toBe(true);for(const row of cases.projects)expect(validate(row.value)).toBe(row.valid);for(const row of cases.contexts){const sql=db.query("select ?1 = \"release\" and ?2 = \"off\" and ?3 = 0 and ?4 = ?5 and ?4 = ?6 and ?4 = ?7 as accepted").get(row.mode,row.snapshot,Number(row.marker),...row.roots) as {accepted:number};expect(liveRootAcceptedV1(row.mode,row.snapshot,row.marker,row.roots)).toBe(Boolean(sql.accepted));expect(Boolean(sql.accepted)).toBe(row.valid);}}finally{db.close();}});

test("the actual release target owns live Hub acceptance",async()=>{
  const root=process.cwd();
  const base="../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
  const {createBuildBootstrapCapabilitiesV1}=await import(base+"📥️caller/📤️child/🟦️.ts");
  const project=(await import("../../../../🌎️hub/📦️packages/🟦️typescript/📋️project.json")).default;
  const selection=["run","os-hub-ts:test-authenticated-cad","--configuration=release"];
  const environment={...process.env,SEMIO_BUILD_MODE:"release"};
  delete environment.SEMIO_SCRIPT_CAPABILITIES;
  const capabilities=await createBuildBootstrapCapabilitiesV1(root,selection,environment);
  expect(project.targets["test-authenticated-cad"]).toMatchObject({executor:"repo:script",cache:false,options:{cwd:"🌎️hub/🧪️testing/🎛️run/🚪️acceptance",command:"repo ./📜️script.ts test authenticated-cad"}});
  expect(capabilities.selection).toEqual(["repo",...selection]);
  expect(liveReleaseSelectionAcceptedV1(capabilities.selection)).toBe(true);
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
    const oracle=db.query("select json_array_length(?1) in (3,4) and json_extract(?1,'$[0]')='repo' and json_extract(?1,'$[1]')='run' and json_extract(?1,'$[2]')='os-hub-ts:test-authenticated-cad' and coalesce(json_extract(?1,'$[3]'),'--configuration=release')='--configuration=release' as accepted");
    for(const row of cases.selections){
      const result=oracle.get(JSON.stringify(row.args)) as {accepted:number};
      expect(Boolean(result.accepted)).toBe(row.valid);
      expect(liveReleaseSelectionAcceptedV1(row.args)).toBe(row.valid);
    }
  } finally {db.close();}
});
