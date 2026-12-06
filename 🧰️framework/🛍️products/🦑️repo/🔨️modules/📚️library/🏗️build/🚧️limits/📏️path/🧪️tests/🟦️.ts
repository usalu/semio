import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {checkoutSnapshotShortBaseV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import {limitsCheckV1,limitsFormatV1} from "../../🟦️.ts";
import {limitsPathBudgetV1,limitsPathRowV1,limitsPathRowsV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const file=(row:{first:string;fileLength:number})=>row.first+"/"+"f".repeat(row.fileLength-row.first.length-1);
const budgetOf=(row:{rootLength:number;prefixLength:number})=>({rootLength:row.rootLength,prefix:"/"+"p".repeat(row.prefixLength-2)+"/"});
const write=(directory:string,path:string)=>{mkdirSync(dirname(join(directory,path)),{recursive:true});writeFileSync(join(directory,path),"{}");};
const scratch=(run:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"semio-limits-path-"));try{run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("the budget prefix is the base the checkout snapshots are materialized below plus the longest identifier",scratch(directory=>{
 const environment={SEMIO_LAND_CACHE:join(directory,"cache")},budget=limitsPathBudgetV1(directory,environment);
 expect(budget.prefix).toBe(join(checkoutSnapshotShortBaseV1(directory,environment),"0".repeat(12))+"/".replace("/",process.platform==="win32"?"\\":"/"));
 expect(budget.rootLength).toBe(directory.length);
}));

test("every fixture case is refused or warned at the exact length and equals an independent pathlib computation (oracle: Python)",()=>{
 const rows=fixture.cases.map(row=>{const found=limitsPathRowV1(budgetOf(row),file(row));return {value:found?.value??(row.expected.value===null?null:row.expected.value),status:found?.status??(row.expected.status==="excluded"?"excluded":"ok")};});
 expect(rows).toEqual(fixture.cases.map(row=>row.expected));
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(fixture.cases.map(row=>row.expected));
});

test("a walk below a checkout names every file near or over the bound, longest first, and skips what is never materialized",scratch(directory=>{
 const budget={rootLength:directory.length,prefix:"/"+"p".repeat(33)+"/"},room=256-fixture.margin-directory.length-1,name=(length:number)=>"✏️s/"+"f".repeat(length-4);
 for(const length of [room,room+1,256-budget.prefix.length+1])write(directory,name(length));
 write(directory,".🧬semio/"+"g".repeat(room+60));write(directory,"node_modules/"+"h".repeat(room+60));
 expect(limitsPathRowsV1(directory,[""],undefined,undefined,budget).map(row=>[row.subject.length,row.status])).toEqual([[256-budget.prefix.length+1,"over"],[room+1,"near"]]);
}));

test("repo limits reports an overlong file that is no source file and prints it in both languages",scratch(directory=>{
 const environment={SEMIO_LAND_CACHE:join(directory,"cache")},budget=limitsPathBudgetV1(directory,environment),path="✏️s/"+"f".repeat(256-budget.prefix.length+1-9)+".json";
 write(directory,path);
 const report=limitsCheckV1(directory,[path],{environment}),row=report.rows.find(one=>one.kind==="path");
 expect(row).toMatchObject({kind:"path",subject:path,value:257,limit:256,status:"over"});
 expect(report.counts.over).toBe(1);
 expect(limitsFormatV1(report,"en").join("\n")).toContain("257 of 256 characters");
 expect(limitsFormatV1(report,"de").join("\n")).toContain("257 von 256 Zeichen");
}));
