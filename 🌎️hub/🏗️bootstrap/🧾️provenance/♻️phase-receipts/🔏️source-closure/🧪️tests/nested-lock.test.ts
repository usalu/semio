/** 🔐️ A nested Cargo workspace lock changes only its own catalog phase key. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import fixture from "./nested-lock.json" with {type:"json"};
import {componentWorkspaceLockInputsV1,sourceClosureDigestV1} from "../🟦️.ts";
import {phaseKeySha256V1} from "../../🟦️.ts";

test("component phase keys bind their actual Cargo workspace lock",()=>{
 const root=mkdtempSync(join(tmpdir(),"catalog-lock-")),db=new Database(":memory:"),sha=(x:string)=>createHash("sha256").update(x).digest("hex"),common={generationId:"generation",phase:"",inputHashes:[] as string[],recipe:"release",lockfileSha256:sha("root-lock"),toolchain:"tool",target:"wasm32-wasip2",features:[],prerequisiteReceiptIds:[]};
 const ws=(dir:string)=>`[workspace]\nmembers=["crate"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nmember-manifests=["crate/Cargo.toml"]\nowner-manifests=["*/Cargo.toml"]\n`,crate=(dir:string)=>`[package]\nname="${dir}"\nversion="0.1.0"\nworkspace=".."\n`;
 try{
  for(const name of ["root","a","b"]){const workspace=name==="root"?root:join(root,name),dir=join(workspace,"crate");mkdirSync(dir,{recursive:true});writeFileSync(join(workspace,"Cargo.toml"),ws(name));writeFileSync(join(workspace,"Cargo.lock"),name+"-lock");writeFileSync(join(dir,"Cargo.toml"),crate(name));}
  const key=(name:string)=>phaseKeySha256V1({...common,phase:name,inputHashes:[sha("source"),...componentWorkspaceLockInputsV1(root,join(name==="root"?root:join(root,name),"crate","Cargo.toml"))]});
  const before=Object.fromEntries(fixture.cases.map(row=>[row.phase,key(row.phase)]));writeFileSync(join(root,"a","Cargo.lock"),"a-lock-changed");
  for(const row of fixture.cases){const changed=before[row.phase]!==key(row.phase),oracle=Boolean(db.query("select ? = ?").values(row.phase,"a")[0]![0]);expect(changed).toBe(row.changes);expect(changed).toBe(oracle);}
  expect(componentWorkspaceLockInputsV1(root,join(root,"crate","Cargo.toml"))).toEqual([]);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

 test("nested workspace inherited path dependencies participate in the owning closure",()=>{
 const root=mkdtempSync(join(tmpdir(),"catalog-dependency-")),db=new Database(":memory:");
 try {
  const files:Record<string,string>={"Cargo.toml":"[workspace]\nmembers=[\"rootcrate\"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nmember-manifests=[\"rootcrate/Cargo.toml\"]\nowner-manifests=[\"*/Cargo.toml\"]\n", "Cargo.lock":"root-lock", "a/Cargo.toml":"[workspace]\nmembers=[\"crate\",\"shared\"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nmember-manifests=[\"crate/Cargo.toml\",\"shared/Cargo.toml\"]\n[workspace.dependencies.shared]\npath=\"shared\"\n", "a/crate/Cargo.toml":"[package]\nname=\"consumer\"\nversion=\"0.1.0\"\nworkspace=\"..\"\n[dependencies]\nshared={workspace=true}\n", "a/shared/Cargo.toml":"[package]\nname=\"shared\"\nversion=\"0.1.0\"\nworkspace=\"..\"\n", "a/shared/src/lib.rs":fixture.dependency.before};
  for(const [path,value] of Object.entries(files)){mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),value);}
  const digest=()=>sourceClosureDigestV1(root,"a/crate/Cargo.toml","Cargo.lock").digest,before=digest();writeFileSync(join(root,"a/shared/src/lib.rs"),fixture.dependency.after);
  expect(before!==digest()).toBe(fixture.dependency.changes);
  expect(before!==digest()).toBe(Boolean(db.query("select ? != ?").values(fixture.dependency.before,fixture.dependency.after)[0]![0]));
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
