import assert from "node:assert/strict";
/** 🧾 Requires one pre-application native batch verdict without any landed or rolled-back member. */
export function requireNoPublishedPreparationV1(log:string){
 const reports=[...log.matchAll(/^\{\r?\n  "version": 1,\r?\n  "status": .*?^\}/gmsu)].map(([text])=>JSON.parse(text)).filter(row=>row.version===1&&Array.isArray(row.landed)&&Array.isArray(row.results));
 assert.equal(reports.length,1,"One terminal native batch verdict required");const report=reports[0];assert(["refused","queued"].includes(report.status),"No pre-application verdict");assert.deepEqual(report.landed,[]);assert.deepEqual(report.results.map((r:{id:string})=>r.id),["mm","nn","mp","r","ne"]);
 for(const row of report.results){assert.equal(row.mode,"land");assert(["refused","checked","failed","unverified","queued"].includes(row.status));assert.equal(row.landings,false);assert.equal(row.rollback,"");assert(!row.unpublished||row.unpublished.length===0)}return report;
}
