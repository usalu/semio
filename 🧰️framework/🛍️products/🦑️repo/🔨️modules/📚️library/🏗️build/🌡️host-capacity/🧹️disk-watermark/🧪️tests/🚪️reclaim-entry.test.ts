import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./🚪️reclaim-entry.json";
import schema from "./🚪️reclaim-entry.schema.json";
import Ajv from "ajv";
import {diskWatermarkRepoCommandV1} from "../🔌️real/🟦️.ts";

test("reclaim selects the verified installed dispatcher rather than PATH",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x.get("command") or ([x["verified"]] if x["verified"] else None) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.expected));
 for(const row of cases){const run=()=>diskWatermarkRepoCommandV1(row.command as [string,...string[]]|undefined,()=>row.verified);if(row.expected===null)expect(run).toThrow();else expect(run(),row.name).toEqual(row.expected);}
});
