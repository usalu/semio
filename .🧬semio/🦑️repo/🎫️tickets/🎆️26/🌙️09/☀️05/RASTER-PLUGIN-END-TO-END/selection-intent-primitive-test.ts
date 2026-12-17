import assert from "node:assert/strict";
import {mkdir,readFile,writeFile,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
const root=import.meta.dir,generated=join(root,"🗑️generated"),source=join(generated,"intent-primitive-test.rs"),binary=join(generated,"intent-primitive-test");
const fixture=await Bun.file(join(root,"selection-intent-primitive.fixture.json")).json();
const db=new Database(":memory:"),oracle=db.query("select case when ? = 1 and ? = ? and ? = ? then 1 else 0 end as valid");
for(const c of fixture.cases){const result=oracle.get(c.active?1:0,c.witnessOwner,c.currentOwner,c.captured,c.current) as {valid:number};assert.equal(result.valid===1,c.valid,c.id);}db.close();
const expected=Object.fromEntries(fixture.cases.map((row:{id:string;valid:boolean})=>[row.id,row.valid]));
const actual=await readFile(join(root,"selection-intent-authority.rs"),"utf8");assert(actual.includes("pub struct SelectionIntentAuthority"));
const literal=JSON.stringify(resolve(root,"selection-intent-authority.rs"));
const test=`mod actual {
 include!(${literal});
 #[test] fn actual_owner_lifecycle_and_overflow(){
  let mut first=SelectionIntentAuthority::new();let second=SelectionIntentAuthority::new();
  let original=first.capture().expect("fresh owner");
  assert_eq!(first.is_current(original),${expected.fresh});
  assert_eq!(second.is_current(original),${expected.foreign});
  first.selection_intent();assert_eq!(first.is_current(original),${expected["same-value-intent"]});
  let after=first.capture().unwrap();first.retire();assert_eq!(first.is_current(after),${expected.retired});assert!(first.capture().is_none());
  let mut exhausted=SelectionIntentAuthority::new();exhausted.revision=u64::MAX;let last=exhausted.capture().unwrap();exhausted.selection_intent();assert_eq!(exhausted.is_current(last),${expected["revision-overflow"]});assert!(exhausted.capture().is_none());
  let another=SelectionIntentAuthority::new();assert!(another.capture().is_some());assert!(!another.is_current(original));
 }
}
`;
await mkdir(generated,{recursive:true});assert(!(await Bun.file(source).exists())&&!(await Bun.file(binary).exists()),"test output exists");
await writeFile(source,test,{flag:"wx"});
const run=async(args:string[])=>{const p=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await p.exited,0,"repo "+args.join(" "));};
try{await run(["capacity","run","--memory=256","--","repo","tools","exec","--light","rustc","--","--test",source,"-o",binary]);await run(["capacity","run","--memory=256","--",binary]);console.log("actual staged authority and SQLite fixture passed",fixture.cases.length);}finally{await rm(source,{force:true});await rm(binary,{force:true});}
