import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./pdf-cut-cases.json" with {type:"json"};
import {validPdfCutObservation} from "./pdf-cut.ts";

test("retained compiler observation is bound to the exact source cut",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sys; print(json.dumps([r['status']==0 and r['cwd']==r['root'] and r['manifest']==r['root']+'/🌎️hub/Cargo.toml' for r in json.load(sys.stdin)]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.accepted));
 for(const row of cases)expect(validPdfCutObservation(row.root,{cwd:row.cwd,manifest:row.manifest,status:row.status,cancelled:false,command:"cargo"})).toBe(row.accepted);
});
