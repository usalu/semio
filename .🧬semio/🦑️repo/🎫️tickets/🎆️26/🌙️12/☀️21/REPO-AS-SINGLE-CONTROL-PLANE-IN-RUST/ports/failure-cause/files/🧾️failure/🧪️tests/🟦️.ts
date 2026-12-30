import{expect,test}from"bun:test";
import{failureTailV1}from"../🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};

for(const row of corpus.cases)test(row.name,()=>{const tail=failureTailV1();tail.add(row.line);expect(tail.lines()).toEqual([row.kept]);});
test("only the newest twenty lines of at most 300 characters are kept",()=>{
 const tail=failureTailV1(),lines=Array.from({length:50},(_,index)=>`line ${index} ${"x".repeat(400)}`);
 for(const line of["",...lines])tail.add(line);
 expect(tail.lines()).toEqual(lines.slice(-20).map(line=>line.slice(0,300)));
});
