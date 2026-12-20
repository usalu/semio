import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import recovery from"./recovery.json"with{type:"json"};
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import Ajv from"ajv";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import cases from"./🔣️.json"with{type:"json"};
import{nativeUnpublishedAsifInactiveV1,nativeUnpublishedAsifRosterV1,NativeUnpublishedRecoveryBusyV1,nativeUnpublishedReleaseV1}from"../🟦️.ts";
test("only an exact inactive unpublished ASIF envelope may be retained",()=>{const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Observation"}),run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);const oracle=JSON.parse(run.stdout);for(const row of cases){expect(validate(row.input),row.id).toBe(true);expect(nativeUnpublishedAsifInactiveV1(row.input),row.id).toBe(row.expected);expect(oracle[row.id],row.id).toBe(row.expected);}expect(nativeUnpublishedAsifInactiveV1({...cases[0]!.input,format:"raw"})).toBe(false);});
test("roster extraction refuses malformed or unresolvable inventory",()=>{expect(nativeUnpublishedAsifRosterV1({images:[{"image-path":"/image","system-entities":[{"mount-point":"/m"}]}]},x=>x)).toEqual([{image:"/image",mounts:["/m"]}]);for(const input of [{},{images:[{"image-path":"/image"}]},{images:[{"image-path":"relative","system-entities":[]}]}])expect(()=>nativeUnpublishedAsifRosterV1(input,x=>x)).toThrow();expect(()=>nativeUnpublishedAsifRosterV1({images:[{"image-path":"/image","system-entities":[]}]},()=>{throw Error("unreadable");})).toThrow();});

test("only an observed holder defers the exact recovery attempt",async()=>{using db=new Database(":memory:");for(const row of recovery){const run=()=>nativeUnpublishedReleaseV1(async()=>{if(row.failure==="busy")throw new NativeUnpublishedRecoveryBusyV1();if(row.failure==="invalid")throw Error("topology changed");});const oracle=(db.query("select case ? when 'none' then 'true' when 'busy' then 'false' else 'throw' end as verdict").get(row.failure) as {verdict:string}).verdict;if(row.expected==="throw"){await expect(run(),row.name).rejects.toThrow("topology changed");expect(oracle).toBe("throw");}else{expect(await run(),row.name).toBe(row.expected);expect(oracle).toBe(String(row.expected));}}});
