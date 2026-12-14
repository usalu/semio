import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./activation-module-cases.json" with {type:"json"};
import {selectPdfModule,validCutPdfProof} from "./activation-module.ts";

test("explicit PDF module needs proof and cut-scoped product custody",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,re,sys; print(json.dumps([r['module'] is None or bool(r['proof'] and re.fullmatch(r'/products/c/[0-9a-f]{64}/browser/prototype/modules/📘️stdio-pdf',r['module'])) for r in json.load(sys.stdin)]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.accepted));
 for(const row of cases){const run=()=>selectPdfModule("/products",row.module??undefined,row.proof,"📘️stdio-pdf");if(row.accepted)expect(run()).toBe(row.module??"/products/browser/prototype/modules/📘️stdio-pdf");else expect(run).toThrow();}
});

test("canonical witness binds the PDF identity, receipt identity and fingerprints",()=>{
 const digest="a".repeat(64),files={"core.wasm":"b".repeat(64)},path=`/products/c/${digest}/browser/prototype/modules/📘️stdio-pdf`;
 const cases=[{receipt:{pluginId:"stdio-pdf",sourceTreeDigest:digest},files},{receipt:{pluginId:"other",sourceTreeDigest:digest},files},{receipt:{pluginId:"stdio-pdf",sourceTreeDigest:"invalid"},files},{receipt:{pluginId:"stdio-pdf",sourceTreeDigest:digest},files:{}}];
 const oracle=spawnSync("python3",["-I","-c","import json,sys; d=json.load(sys.stdin); print(json.dumps([r['receipt']['pluginId']=='stdio-pdf' and len(r['receipt']['sourceTreeDigest'])==64 and bool(r['files']) for r in d['cases']]))"],{input:JSON.stringify({digest,cases}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const [index,proof] of cases.entries())expect(validCutPdfProof(proof)).toBe(expected[index]);
});
