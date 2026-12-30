/** 🌊️ Contract: no background read begins while the swap of the host stands at the line above which a running read may compute nothing (its bound answers `hold`), because it would hold memory and only prepare; both sides judge by the same line, and the service says once why it waits. The cases are the data file beside this one.
 * @see ../../../🕸️graph/🔭️read/📏️bound/🟦️.ts */
import{expect,test}from"bun:test";
import{graphReadBoundTextV1,graphReadBoundV1,graphReadSwapFullV1,GRAPH_READ_BOUND_POLICY_V1}from"../../../🕸️graph/🔭️read/📏️bound/🟦️.ts";
import table from"./🔣️.json"with{type:"json"};

for(const row of table.cases)test(row.name,()=>{
 const host={totalMegabytes:row.totalMegabytes,swapUsedMegabytes:row.swapUsedMegabytes};
 expect(graphReadSwapFullV1(host)).toBe(row.full);
 const running=graphReadBoundV1({sample:{pressure:"normal",availableMegabytes:9000,parentMegabytes:1000,parentGrantMegabytes:2800,grantedMegabytes:2800,children:[{pid:1,megabytes:600}],...host} as never,workerPeakMegabytes:600,cores:8,currentWidth:1});
 expect(running.hold,"a running read is held by the same line").toBe(row.full);
});

test("the reason is said in both languages with the figures and the line",()=>{
 const fields={swap:21531,total:32768,line:Math.ceil(32768*GRAPH_READ_BOUND_POLICY_V1.swapDangerBasisPoints/10000)};
 for(const language of["en","de"]as const){const text=graphReadBoundTextV1("swapFull",fields,language);expect(text).toContain("21531");expect(text).toContain("18023");expect(text).not.toMatch(/\{[a-z]+\}/u);}
});

test("the service asks this rule before it begins a refresh",async()=>{
 const source=await Bun.file(new URL("../../../🕸️graph/🟦️.ts",import.meta.url)).text();
 expect(source).toMatch(/refreshDeferred:async\(\)=>await swapFull\(\)\|\|/u);
});
