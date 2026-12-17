import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cargoWorkspaceForManifest,publishSelectedCargoWorkspaceMembershipV1} from "../../../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import {cargoMembershipDriftV1,CargoMembershipStaleV1} from "../🟦️.ts";
test("bounded drift reports exact membership and exclusion disagreements",()=>{using db=new Database(":memory:");for(const row of rows){const result=cargoMembershipDriftV1(row.authored,row.expected,row.authoredExclude,row.expectedExclude);for(const field of ["missing","extra","excludeMissing","excludeExtra","excludedMembers"] as const)expect(result[field]).toEqual(row[field]);const sql=db.query("select json_group_array(value) v from json_each(?1) where value not in (select value from json_each(?2))");expect(JSON.parse((sql.get(JSON.stringify(row.expected),JSON.stringify(row.authored)) as {v:string}).v)).toEqual(result.missing);expect(new CargoMembershipStaleV1("Cargo.toml",result).message).toBe("Cargo source membership is stale: Cargo.toml");}const many=Array.from({length:30},(_,i)=>String(i).padStart(2,"0"));const limited=cargoMembershipDriftV1([],many,[],[]);expect(limited.missing).toHaveLength(16);expect(limited.omitted).toBe(14);});

test("selected publisher check reports typed bounded drift without writing",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cargo-drift-"));
 try{
  const source='[workspace]\nresolver="2"\nmembers=["alpha"]\nexclude=[]\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=["*/Cargo.toml"]\nowner-manifests=[]\nexclude-patterns=[]\n';
  writeFileSync(join(root,"Cargo.toml"),source);
  for(const name of ["alpha","beta"]){mkdirSync(join(root,name));writeFileSync(join(root,name,"Cargo.toml"),'[package]\nname="'+name+'"\nversion="0.1.0"\nworkspace=".."\n');}
  const owner=cargoWorkspaceForManifest(root,"Cargo.toml");let failure:unknown;
  try{publishSelectedCargoWorkspaceMembershipV1(root,owner,"check",[owner]);}catch(error){failure=error;}
  expect(failure).toBeInstanceOf(CargoMembershipStaleV1);
  expect((failure as CargoMembershipStaleV1).message).toBe("Cargo source membership is stale: Cargo.toml");
  expect((failure as CargoMembershipStaleV1).detail).toEqual({missing:["beta"],extra:[],excludeMissing:[],excludeExtra:[],excludedMembers:[],omitted:0});
  expect(readFileSync(join(root,"Cargo.toml"),"utf8")).toBe(source);
 }finally{rmSync(root,{recursive:true,force:true});}
});
