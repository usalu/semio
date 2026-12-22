import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./cut-inputs.json";
import schema from "../🧬️schema/🔣️.json";
import {schedulerInputsV1,schedulerSourceDigestV1} from "../🟦️.ts";

test("each scheduler cut uses its own admitted process-owner roster",()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket scratch required");const root=mkdtempSync(join(base,"sched-cut-")),validate=new Ajv({strict:true}).compile(schema.definitions.ProcessOwnerInputsContract);
 try{
  const cuts=fixture.map((row,index)=>{expect(validate(row.inputs),row.name).toBe(true);const dir=join(root,String(index)),source=join(dir,"owner"),manifest=join(dir,"Cargo.toml");mkdirSync(join(source,"🔖️scheduler","🧬️schema"),{recursive:true});writeFileSync(manifest,'[[bin]]\nname = "semio-build-scheduler"\npath = "owner/standalone.rs"\n');writeFileSync(join(dir,"Cargo.lock"),"lock");writeFileSync(join(source,"standalone.rs"),"standalone");writeFileSync(join(source,"🔖️scheduler","🧬️schema","🔣️.json"),JSON.stringify({definitions:{ProcessOwnerInputs:{const:row.inputs}}}));for(const file of row.inputs)writeFileSync(join(source,file),file);return {manifest,source};});
  for(const [index,row] of fixture.entries()){const cut=cuts[index]!;expect(schedulerInputsV1(cut.manifest)).toEqual([cut.manifest,join(root,String(index),"Cargo.lock"),join(cut.source,"standalone.rs"),...row.inputs.map(path=>join(cut.source,path))]);expect(schedulerSourceDigestV1(cut.manifest)).toHaveLength(64);}
  const before=schedulerSourceDigestV1(cuts[0]!.manifest);writeFileSync(join(cuts[1]!.source,"child.rs"),"changed");expect(schedulerSourceDigestV1(cuts[0]!.manifest)).toBe(before);
  const policy=join(cuts[1]!.source,"🔖️scheduler","🧬️schema","🔣️.json");for(const invalid of [[],["owner.rs","owner.rs"],["/outside"],["C:\\outside"],["C:outside"]]){writeFileSync(policy,JSON.stringify({definitions:{ProcessOwnerInputs:{const:invalid}}}));expect(()=>schedulerInputsV1(cuts[1]!.manifest)).toThrow();}writeFileSync(policy,"{}");expect(()=>schedulerInputsV1(cuts[1]!.manifest)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
