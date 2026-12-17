import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./supervisor-fixture.json" with {type:"json"};
import {readOwnedReadyV1,readOwnedPrivateHubLinkV1,assertOfferedV1,assertSupervisorGrantV1,standaloneGis2dSourceCutV1,standaloneGis3dSourceCutV1,retainedHubSourceCutV1} from "./supervisor.mjs";
test("supervisor accepts only owned loopback readiness and an offered broker",()=>{expect(new Ajv().validate({type:"object",required:["version","ready","offered","stages","grants","privateLinks","privatePackages","standaloneCut","standalone3dCut","retainedHubCut"],properties:{version:{const:1},ready:{type:"array"},offered:{type:"array"},grants:{type:"array"},privateLinks:{type:"array"},privatePackages:{type:"string"},standaloneCut:{type:"array"},standalone3dCut:{type:"array"},retainedHubCut:{type:"array"},stages:{type:"array",items:{type:"string"}}},additionalProperties:false},fixture)).toBe(true);const db=new Database(":memory:");try{db.exec("create table result(kind text, actual text, expected text)");for(const row of fixture.ready){const actual=readOwnedReadyV1(row.kind,row.line);db.query("insert into result values(?,?,?)").run(row.kind,actual,row.url);expect(actual).toBe(row.url);}expect((db.query("select count(*) n from result where actual is not expected").get() as {n:number}).n).toBe(0);for(const row of fixture.offered){if(row.valid)expect(()=>assertOfferedV1(row.value)).not.toThrow();else expect(()=>assertOfferedV1(row.value)).toThrow();}}finally{db.close();}});

import ts from "typescript";
import {readFileSync} from "node:fs";
test("supervisor orders owned readiness, broker and real acceptance stages",()=>{const url=new URL("./supervisor.mjs",import.meta.url),source=readFileSync(url,"utf8"),tree=ts.createSourceFile(url.pathname,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),names:string[]=[];const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node))names.push(node.expression.getText(tree));ts.forEachChild(node,visit);};visit(tree);expect(tree.statements.some(statement=>ts.isFunctionDeclaration(statement)&&statement.name?.text==="main"&&statement.body?.statements.some(candidate=>ts.isVariableStatement(candidate)&&candidate.declarationList.declarations.some(declaration=>declaration.name.getText(tree)==="say")))).toBe(true);expect(names).toContain("readLiveHostCapacityReservationV1");expect(names).toContain("terminateOwnedChildTreeGracefullyV1");expect(source.indexOf('spawnOwned("hub"')).toBeLessThan(source.indexOf("await waitReady(hub)"));expect(source.indexOf("await waitReady(hub)")).toBeLessThan(source.indexOf('spawnOwned("shell"'));expect(source.indexOf("assertOfferedV1(await response.json())")).toBeLessThan(source.indexOf("for(const stage of shellAcceptanceStagesV1"));for(const stage of fixture.stages)expect(source).toContain(JSON.stringify(stage));expect(source).toContain('privateOrigin?[privateOrigin,"--packages",'+JSON.stringify(fixture.privatePackages)+',privateHubCut]');});

test("supervisor accepts a live 1-to-4-job startup reservation of at least 1024 MiB",()=>{const db=new Database(":memory:");try{for(const row of fixture.grants){const value=row.value;const result=db.query("select typeof(?1) = 'integer' and typeof(?2) = 'integer' and ?2 between 1 and 4 and ?1 >= 1024 as valid").get(value?.reservedMegabytes??null,value?.jobs??null) as {valid:number|null};expect(result.valid===1).toBe(row.valid);if(row.valid)expect(()=>assertSupervisorGrantV1(value)).not.toThrow();else expect(()=>assertSupervisorGrantV1(value)).toThrow();}}finally{db.close();}});

test("retained GIS2D capture borrows the exact owned playground URL",()=>{
 const source=readFileSync(new URL("./supervisor.mjs",import.meta.url),"utf8");
 const tree=ts.createSourceFile("supervisor.mjs",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
 let branch:ts.IfStatement|undefined;
 const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(tree)==="standalone")branch=node;ts.forEachChild(node,visit);};visit(tree);
 const standalone=branch?.thenStatement.getText(tree)??"";
 for(const c of fixture.standaloneCut)expect(standaloneGis2dSourceCutV1(c.args)).toBe(c.sourceCut);
 expect(standalone).toContain('"gis2d","react","prototype",standaloneCut');
 expect(standalone.indexOf("await waitReady(view)")).toBeGreaterThan(standalone.indexOf('spawnOwned("gis2d"'));
 expect(standalone.indexOf('spawnOwned("acceptance-gis2d"')).toBeGreaterThan(standalone.indexOf("await waitReady(view)"));
 expect(standalone).toContain('SEMIO_GIS_CAPTURE_BASE_URL:url,SEMIO_GIS_CAPTURE_MODE:"retained"');
 expect(standalone).toContain("view.exit.then");
 expect(standalone).not.toContain("local-session");
});

test("the supervisor only forwards the selected retained Hub broker link",()=>{
 const db=new Database(":memory:"),base={version:1,directory:"/workspace/.cache/diagnostics/test/data",sourceDigest:"a".repeat(64),runId:"b".repeat(32),profileId:"developer",origin:"http://127.0.0.1:8898"};
 try{for(const row of fixture.privateLinks){
  const value={...base,...(row.fault==="origin"?{origin:"http://127.0.0.1:8899"}:{}),...(row.fault==="digest"?{sourceDigest:"gis"}:{}),...(row.fault==="run"?{runId:"other"}:{}),...(row.fault==="secret"?{secret:"must-not-be-emitted"}:{}),...(row.fault==="profileType"?{profileId:null}:{}),...(row.fault==="profileLength"?{profileId:"a".repeat(65)}:{})};
  const link=readOwnedPrivateHubLinkV1("[dev-local-hub] retained session "+JSON.stringify(value),base.origin);
  expect(Boolean(db.query("select ?='none'").values(row.fault)[0]![0])).toBe(row.valid);expect(link).toEqual(row.valid?base:null);
 }}finally{db.close();}
});

test("the supervisor hands the retained Hub its exact digest",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.retainedHubCut){
   const expected=db.query("select case when json_array_length(?1)<>1 then null when json_extract(?1,'$[0]')='--retained-hub' then '--source-cut' when substr(json_extract(?1,'$[0]'),1,15)='--retained-hub=' and length(json_extract(?1,'$[0]'))=79 and substr(json_extract(?1,'$[0]'),16) not glob '*[^0-9a-f]*' then '--source-cut='||substr(json_extract(?1,'$[0]'),16) end as value").get(JSON.stringify(row.args)) as {value:string|null};
   expect(expected.value).toBe(row.sourceCut);
   expect(retainedHubSourceCutV1(row.args)).toBe(row.sourceCut);
  }
 }finally{db.close();}
});

test("retained GIS3D owns both acceptance stages and its exact origin",()=>{
 const source=readFileSync(new URL("./supervisor.mjs",import.meta.url),"utf8");
 for(const row of fixture.standalone3dCut)expect(standaloneGis3dSourceCutV1(row.args)).toBe(row.sourceCut);
 const start=source.indexOf("if(standalone3d)"),end=source.indexOf("if(standalone)",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);const branch=source.slice(start,end);
 expect(branch).toContain('"gis3d","react","prototype",standalone3dCut');expect(branch).toContain("await waitReady(view)");expect(branch).toContain('["gis3d","gis3d-deep"]');expect(branch).toContain("SEMIO_GIS_ACCEPTANCE_BASE_URL:url");expect(branch).toContain("view.exit.then");
});
