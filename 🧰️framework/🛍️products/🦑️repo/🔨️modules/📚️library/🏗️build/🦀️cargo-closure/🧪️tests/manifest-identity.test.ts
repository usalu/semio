import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {manifestClosureV1} from "../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import {closedWorkspaceV1,materializeClosedWorkspaceV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/manifest-identity.json";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("closed Cargo workspace identity follows linked manifest bytes",()=>{
 expect(new Ajv().validate(schema.definitions.ManifestIdentityFixture,fixture)).toBe(true);
 const base=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_TEMP??tmpdir(),"closure-identity-"))),root=join(base,"source"),generated=join(base,"generated");
 try{
  mkdirSync(join(root,"app"),{recursive:true});
  writeFileSync(join(root,"Cargo.toml"),'[workspace]\nresolver="2"\nmembers=["app"]\n');
  const lock='version = 4\n\n[[package]]\nname = "app"\nversion = "0.1.0"\n';writeFileSync(join(root,"Cargo.lock"),lock);
  const capture=(contents:string)=>{writeFileSync(join(root,"app/Cargo.toml"),contents);return closedWorkspaceV1({root,workspace:root,closure:manifestClosureV1(root,["app"],{scope:"package",tests:"all"})});};
  const before=capture(fixture.before),first=materializeClosedWorkspaceV1(before,generated),after=capture(fixture.after),second=materializeClosedWorkspaceV1(after,generated);
  expect(before.manifest).toBe(after.manifest);expect(before.lock).toBe(after.lock);expect(readFileSync(join(root,"Cargo.lock"),"utf8")).toBe(lock);
  expect(before.digest).not.toBe(after.digest);expect(first.root).not.toBe(second.root);
  expect(capture(fixture.after).digest).toBe(after.digest);expect(materializeClosedWorkspaceV1(after,generated).root).toBe(second.root);
  const closure=manifestClosureV1(root,["app"],{scope:"package",tests:"all"});expect(closedWorkspaceV1({root,workspace:root,closure:{...closure,inputs:[...closure.inputs].reverse()}}).digest).toBe(after.digest);
  const db=new Database(":memory:"),hash=(value:string)=>createHash("sha256").update(value).digest("hex");
  expect((db.query("select ? != ? as changed").get(hash(fixture.before),hash(fixture.after)) as {changed:number}).changed).toBe(1);db.close();
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("same seed and crate roster do not reuse a lock settled before a new edge",()=>{
 const base=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_TEMP??tmpdir(),"closure-edge-"))),root=join(base,"source"),generated=join(base,"generated");
 try{
  for(const name of ["app","bridge","dep"])mkdirSync(join(root,name),{recursive:true});
  writeFileSync(join(root,"Cargo.toml"),'[workspace]\nresolver="2"\nmembers=["app","bridge","dep"]\n');
  writeFileSync(join(root,"bridge/Cargo.toml"),'[package]\nname="bridge"\nversion="0.1.0"\n[dependencies]\ndep={path="../dep"}\n');writeFileSync(join(root,"dep/Cargo.toml"),'[package]\nname="dep"\nversion="0.1.0"\n');
  const seed='version = 4\n\n[[package]]\nname = "app"\nversion = "0.1.0"\ndependencies = [\n "bridge",\n "dep",\n]\n\n[[package]]\nname = "bridge"\nversion = "0.1.0"\ndependencies = [\n "dep",\n]\n\n[[package]]\nname = "dep"\nversion = "0.1.0"\n';writeFileSync(join(root,"Cargo.lock"),seed);
  const capture=(contents:string)=>{writeFileSync(join(root,"app/Cargo.toml"),contents);return closedWorkspaceV1({root,workspace:root,closure:manifestClosureV1(root,["app"],{scope:"package",tests:"all"})});};
  const before=capture(fixture.edgeBefore),first=materializeClosedWorkspaceV1(before,generated,manifest=>{const lock=join(manifest,"..","Cargo.lock"),text=readFileSync(lock,"utf8");writeFileSync(lock,text.replace(' "bridge",\n "dep",',' "bridge",'));});
  const after=capture(fixture.edgeAfter),second=materializeClosedWorkspaceV1(after,generated);expect(before.crates).toEqual(after.crates);expect(before.manifest).toBe(after.manifest);expect(before.lock).toBe(after.lock);expect(first.root).not.toBe(second.root);
  const old=readFileSync(join(first.root,"Cargo.lock"),"utf8"),current=readFileSync(join(second.root,"Cargo.lock"),"utf8"),db=new Database(":memory:");try{const oracle=db.query("select instr(?1,' \"bridge\",'||char(10)||' \"dep\",')=0 and instr(?2,' \"bridge\",'||char(10)||' \"dep\",')>0 as correct").get(old,current) as {correct:number};expect(oracle.correct).toBe(1);}finally{db.close();}
 }finally{rmSync(base,{recursive:true,force:true});}
});
