import{expect,test}from"bun:test";
import{scanLeakedProcessesV1,type LeakedProcessPortsV1}from"../../🧹️leaked-processes/🟦️.ts";
import{parseWardenProcessTableV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import vectors from"../🧫️fixtures/leaked-servers.json"with{type:"json"};

test("a stdio server behind an abandoned launcher is a leftover, one behind a living client is not",()=>{
 const rows=parseWardenProcessTableV1(vectors.table);
 const ports:LeakedProcessPortsV1={now:()=>Date.UTC(2026,11,8,13,0,0),table:()=>rows,grants:()=>[],protect:()=>[],startOf:pid=>1000+pid,self:()=>new Set(),terminate:async()=>true};
 expect(Object.fromEntries(scanLeakedProcessesV1(vectors.root,ports).rows.map(row=>[row.pid,`${row.action}:${row.reason}`]))).toEqual(vectors.expect);
});
