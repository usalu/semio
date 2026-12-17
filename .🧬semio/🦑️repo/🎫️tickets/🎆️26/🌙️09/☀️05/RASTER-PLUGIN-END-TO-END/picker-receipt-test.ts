import assert from "node:assert/strict";
import {mkdir,readFile,writeFile,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
const root=import.meta.dir,dir=join(root,"🗑️generated"),fixture=await Bun.file(join(root,"picker-receipt.fixture.json")).json();
const db=new Database(":memory:"),q=db.query("select (? and ? and ? and ?) as ok");
for(const c of fixture.cases)assert.equal((q.get(c.active,c.instance,c.document,c.action) as any).ok,c.accept,c.id);db.close();
const cases=fixture.cases.map((c:any)=>`{let mut intents=SelectionIntentAuthority::new();let mut slot=PickerReceiptSlot::new();let n=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).unwrap();${c.active?'':'slot.retire();'}let r=slot.consume_complete(n,&(${c.instance?1:9},${c.document?2:9}),"${c.action?'importPngFile':'other'}");assert_eq!(r.is_some(),${!!c.accept},"${c.id}");if let Some(w)=r{assert!(intents.is_current(w));assert!(slot.consume_complete(n,&(1,2),"importPngFile").is_none());}intents.retire();}`).join('\n');
const authority=JSON.stringify(resolve(root,"selection-intent-authority.rs")),owner=JSON.stringify(resolve(root,"picker-receipt-owner.rs"));
const src=`include!(${authority});include!(${owner});
const REQUEST:u64=0x5253504e;const POLICY:PickerReceiptPolicy=PickerReceiptPolicy::Selection{request:REQUEST,import_action:"importPngFile"};
#[test] fn fixture_identity_and_one_shot(){${cases}}
#[test] fn supersession_and_witness(){let mut intents=SelectionIntentAuthority::new();let mut slot=PickerReceiptSlot::new();let a=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).unwrap();let b=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).unwrap();assert_ne!(a,b);assert!(slot.consume_complete(a,&(1,2),"importPngFile").is_none());intents.selection_intent();let w=slot.consume_complete(b,&(1,2),"importPngFile").unwrap();assert!(!intents.is_current(w));}
#[test] fn policy_and_retirement(){let intents=SelectionIntentAuthority::new();let mut slot=PickerReceiptSlot::new();let a=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).unwrap();assert!(slot.issue(PickerReceiptPolicy::Disabled,REQUEST,"importPngFile",(1,2),&intents).is_none());assert!(slot.issue(POLICY,REQUEST+1,"importPngFile",(1,2),&intents).is_none());assert!(slot.issue(POLICY,REQUEST,"other",(1,2),&intents).is_none());assert!(slot.consume_complete(a,&(1,2),"importPngFile").is_some());let n=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).unwrap();slot.revoke();assert!(slot.consume_complete(n,&(1,2),"importPngFile").is_none());slot.retire();assert!(slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&intents).is_none());}
#[test] fn foreign_owner_and_revoked_witness(){let mut old=SelectionIntentAuthority::new();let fresh=SelectionIntentAuthority::new();let mut slot=PickerReceiptSlot::new();let n=slot.issue(POLICY,REQUEST,"importPngFile",(1,2),&old).unwrap();old.retire();let w=slot.consume_complete(n,&(1,2),"importPngFile").unwrap();assert!(!old.is_current(w));assert!(!fresh.is_current(w));}
`;
await mkdir(dir,{recursive:true});const path=join(dir,"picker-receipt-test.rs"),binary=join(dir,"picker-receipt-test");
const run=async(args:string[])=>{const p=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await p.exited,0)};
try{await writeFile(path,src);await run(["capacity","run","--memory=256","--","repo","tools","exec","--light","rustc","--","--edition=2021","--test",path,"-o",binary]);await run(["capacity","run","--memory=256","--",binary]);console.log("receipt Rust and SQLite fixture passed")}finally{await rm(path,{force:true});await rm(binary,{force:true})}
