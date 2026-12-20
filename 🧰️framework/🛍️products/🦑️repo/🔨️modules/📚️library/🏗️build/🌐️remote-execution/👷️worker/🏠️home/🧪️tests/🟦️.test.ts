import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {remoteExecutionHomeBlobLimitV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};
test("only the declared home is limited to its cache budget",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,os,sys\nr=json.load(sys.stdin)\nprint(json.dumps([min(x['maximum'],x['budget']) if os.path.normpath(x['home'])==os.path.normpath(x['declared']) and x['budget'] is not None else x['maximum'] for x in r]))"],{input:JSON.stringify(cases),encoding:"utf8"});expect(oracle.status).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const [i,row] of cases.entries()){expect(expected[i]).toBe(row.expected);expect(remoteExecutionHomeBlobLimitV1(row.maximum,row.home,{directory:row.declared,budgetBytes:row.budget})).toBe(row.expected);}
});
test("invalid budgets fail closed",()=>{for(const budget of [-1,NaN,Infinity,1.5])expect(()=>remoteExecutionHomeBlobLimitV1(100,"/a",{directory:"/a",budgetBytes:budget})).toThrow();});
