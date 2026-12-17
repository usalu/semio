import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import Ajv from"ajv";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import cases from"./🔣️.json"with{type:"json"};
import{nativeUnpublishedAsifInactiveV1,nativeUnpublishedAsifRosterV1}from"../🟦️.ts";
test("only an exact inactive unpublished ASIF envelope may be retained",()=>{const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Observation"}),run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);const oracle=JSON.parse(run.stdout);for(const row of cases){expect(validate(row.input),row.id).toBe(true);expect(nativeUnpublishedAsifInactiveV1(row.input),row.id).toBe(row.expected);expect(oracle[row.id],row.id).toBe(row.expected);}expect(nativeUnpublishedAsifInactiveV1({...cases[0]!.input,format:"raw"})).toBe(false);});
test("roster extraction refuses malformed or unresolvable inventory",()=>{expect(nativeUnpublishedAsifRosterV1({images:[{"image-path":"/image","system-entities":[{"mount-point":"/m"}]}]},x=>x)).toEqual([{image:"/image",mounts:["/m"]}]);for(const input of [{},{images:[{"image-path":"/image"}]},{images:[{"image-path":"relative","system-entities":[]}]}])expect(()=>nativeUnpublishedAsifRosterV1(input,x=>x)).toThrow();expect(()=>nativeUnpublishedAsifRosterV1({images:[{"image-path":"/image","system-entities":[]}]},()=>{throw Error("unreadable");})).toThrow();});
