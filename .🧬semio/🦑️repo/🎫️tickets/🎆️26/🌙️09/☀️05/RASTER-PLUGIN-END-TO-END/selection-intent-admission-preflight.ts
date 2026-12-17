import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";

const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const files=[
 ["🎮️command/🎟️typed/🦀️.rs","bd7f76f6bfcb396bde5e8831bfb25cdd2dd1a7e52bb3a183a7daacc1270e69f1"],
 ["🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs","76cf451894261797eec0922d1228875bcc4d9ee4e3df5b4778dfe2d10c7e2c31"],
];
const texts=new Map<string,string>();for(const [path,expected] of files){const s=await Bun.file(base+path).text();assert.equal(new Bun.CryptoHasher("sha256").update(s).digest("hex"),expected,path);texts.set(path,s);}
const source=texts.get(files[0]![0]!)!,dispatch=texts.get(files[1]![0]!)!;
for(const anchor of ["pub fn validate(&self,cx:","self.decoder!=cx.native_receiving_identity()","caller.validate_context(cx)?","pub fn original_binding(&self)","self.validate(cx)?;if !self.input_ready()","fixed::<(PendingLatestWinsCommand<A>,PendingLatestWinsCommand<A>)>()"])assert(source.includes(anchor),anchor);
for(const anchor of ["if source.operation.is_none(){","meta.admit_document_revision(","self.tools.live_runtime_instance_id!=Some(meta.instance_id)","let QualifiedToolProof::AppOwned(registration)=&admission.proof","let bytes=size_of::<semio_framework_job::Operation>()","source.operation=Some(operation)","if source.handoff(cx,&mut pending"])assert(dispatch.includes(anchor),anchor);
const rows=await Bun.file(new URL("./selection-intent-admission.fixture.json",import.meta.url)).json();
const validate=new Ajv2020().compile({type:"array",minItems:10,items:{type:"object",additionalProperties:false,required:["name","source","receiving","policy","owner","operation","funded","status","witness"],properties:{name:{type:"string"},source:{enum:["exact","foreign"]},receiving:{enum:["exact","foreign"]},policy:{enum:["guarded","none"]},owner:{enum:["live","missing","changed"]},operation:{enum:["absent","captured","unavailable"]},funded:{type:"boolean"},status:{enum:["capture","capture-unavailable","ordinary","wait","reject","resume","resume-unavailable"]},witness:{type:"boolean"}}}});assert(validate(rows));
const db=new Database(":memory:");db.run("create table cases(name text,source text,receiving text,policy text,owner text,operation text,funded integer,status text,witness integer)");const put=db.prepare("insert into cases values (?,?,?,?,?,?,?,?,?)");for(const r of rows)put.run(r.name,r.source,r.receiving,r.policy,r.owner,r.operation,+r.funded,r.status,+r.witness);
assert.deepEqual(db.query(`select name from cases where status != case when source!='exact' or receiving!='exact' then 'reject' when operation='captured' then 'resume' when operation='unavailable' then 'resume-unavailable' when funded=0 then 'wait' when policy='none' then 'ordinary' when owner='missing' then 'capture-unavailable' else 'capture' end or witness != case when source='exact' and receiving='exact' and (operation='captured' or (operation='absent' and funded=1 and policy='guarded' and owner='live')) then 1 else 0 end`).all(),[]);db.close();
console.log(`exact source hashes and anchors; AJV + SQLite checked ${rows.length} design vectors (candidate not executed)`);
