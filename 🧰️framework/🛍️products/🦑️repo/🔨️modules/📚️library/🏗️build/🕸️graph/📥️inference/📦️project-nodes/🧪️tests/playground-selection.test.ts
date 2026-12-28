import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import ts from"typescript";
import fixture from"./playground-selection.json";

test("project node forwards only admitted playground targets",async()=>{
 const source=ts.createSourceFile("project-nodes.mjs",readFileSync(new URL("../🟨️.mjs",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),matches:ts.IfStatement[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source).includes("@semio-tech/framework-os-dev")&&node.getText(source).includes("playgroundPreparationTargets"))matches.push(node);ts.forEachChild(node,visit);};visit(source);expect(matches).toHaveLength(1);
 const run=new Function("playgroundPreparationTargets","options","name","json","catalogFiles","workspaceRoot","root","contracts","catalogContributions","context","return (async()=>{"+matches[0]!.getText(source)+";return json;})()"),db=new Database(":memory:");
 try{for(const row of fixture.cases){let seen:unknown="unseen";const options=row.admitted?{ownerAdmission:{targets:row.targets===null?{}:{"@semio-tech/framework-os-dev":row.targets}}}:{};const answer=await run(async(...args:unknown[])=>{seen=args[6];return {generated:{}};},options,"@semio-tech/framework-os-dev",{targets:{authored:{}}},[],"workspace","owner",{},[],{});const oracle=db.query("select case when ?1=0 then null else coalesce(?2, json_array()) end value").get(Number(row.admitted),row.targets===null?null:JSON.stringify(row.targets)) as {value:string|null};expect(seen).toEqual(oracle.value===null?undefined:JSON.parse(oracle.value));expect(seen).toEqual(row.expected===null?undefined:row.expected);expect(Object.keys(answer.targets)).toEqual(["authored","generated"]);}}finally{db.close();}
});
