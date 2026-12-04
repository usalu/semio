import{expect,test}from"bun:test";
import Ajv from"ajv";
import ts from"typescript";
import{readFileSync}from"node:fs";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};
import{bindSliceWorkerModeV1,requireSliceWorkerDispatchV1,sliceWorkerReplyV1}from"../🟦️.ts";

test("worker overlay authority binds backend and implementation and never carries a sealed pin",()=>{
 const oracle=new Ajv({strict:true}).compile(schema),identity={backend:fixture.backend,implementation:fixture.implementation};
 for(const row of fixture.cases){const expected=oracle(row.request)&&row.request.backend===identity.backend&&row.request.implementation===identity.implementation;expect(expected).toBe(row.accepted);if(row.accepted){const mode=bindSliceWorkerModeV1(row.request,identity);expect(mode).toBe("overlay-only");let pins=0;expect(sliceWorkerReplyV1(mode,{graph:{selected:true}},()=>{pins++;return "sealed";})).toEqual({type:"done",graph:{selected:true}});expect(pins).toBe(0);}else expect(()=>bindSliceWorkerModeV1(row.request,identity)).toThrow();}
 expect(bindSliceWorkerModeV1(undefined,identity)).toBe("normal");expect(sliceWorkerReplyV1("normal",{graph:{}},()=>"sealed")).toEqual({type:"done",graph:{},generationPin:"sealed"});
});

test("an overlay worker refuses before graph custody, fleet or pin callbacks",()=>{
 let custody=0,fleet=0,pins=0;const work=()=>{requireSliceWorkerDispatchV1(bindSliceWorkerModeV1(fixture.cases[0]!.request,{backend:fixture.backend,implementation:fixture.implementation}));custody++;fleet++;pins++;};
 expect(work).toThrow("Independent selected overlay dispatch is not enabled");expect({custody,fleet,pins}).toEqual({custody:0,fleet:0,pins:0});expect(()=>requireSliceWorkerDispatchV1("normal")).not.toThrow();
});

test("the worker checks Original and mode before custody, fleet and sealed reply",()=>{
 const source=readFileSync(new URL("../../👷️worker.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("worker.ts",source,ts.ScriptTarget.Latest,true),calls=new Map<string,number[]>();
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)){const name=node.expression.getText(tree),positions=calls.get(name)??[];positions.push(node.getStart(tree));calls.set(name,positions);}ts.forEachChild(node,visit);};visit(tree);
 const at=(name:string)=>{const positions=calls.get(name);expect(positions).toHaveLength(1);return positions![0]!;};
 const original=at("routing.checkScriptInvocation"),bind=at("bindSliceWorkerModeV1"),guard=at("requireSliceWorkerDispatchV1");expect(original).toBeLessThan(bind);expect(bind).toBeLessThan(guard);
 for(const name of ["storeGateV1.settle","routing.createIssuedResourceControlV1","workerFleetSliceV1","sliceWorkerReplyV1"])expect(guard).toBeLessThan(at(name));
});
