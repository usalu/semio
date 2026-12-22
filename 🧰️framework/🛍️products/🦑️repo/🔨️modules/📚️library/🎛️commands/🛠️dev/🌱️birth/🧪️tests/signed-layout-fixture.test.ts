import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import ts from "typescript";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import wire from "../../📸️cut/🧬️schema/📨️child.json" with {type:"json"};
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import {signedLayoutFixtureChildArgumentsV1,rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./signed-layout-fixture.json" with {type:"json"};

test("the signed Layout fixture child is declared under the owned release launcher's own selection",()=>{
 const child=signedLayoutFixtureChildArgumentsV1();
 expect([...child]).toEqual(fixture.expected);
 expect(Object.isFrozen(child)).toBe(true);
 expect(child.join(" ")).toBe(fixture.expected.join(" "));
});

test("signed release requests require their exact owned selection and source cut",()=>{
 const base=["dev","playground","layout","react","release","--signed-layout-fixture"];
 for(const flag of ["--source-cut","--source-cut="+"a".repeat(64)])expect(rootDevPlaygroundRequestV1([...base,flag])).toMatchObject({variant:"layout",renderer:"react",profile:"release",signedLayoutFixture:true,sourceCut:true});
 for(const args of [base,[...base,"--source-cut=INVALID"],[...base.slice(0,4),"prototype",...base.slice(5),"--source-cut"],[...base.slice(0,2),"draw",...base.slice(3),"--source-cut"],[...base,"--serve-existing","--source-cut"],[...base,"--signed-layout-fixture","--source-cut"]])expect(rootDevPlaygroundRequestV1(args)).toBeNull();
});

test("signed request selection matches SQLite",()=>{
 const db=new Database(":memory:");try{for(const variant of ["layout","draw"])for(const renderer of ["react","wgpu"])for(const profile of ["prototype","release"])for(const cut of [false,true]){const args=["dev","playground",variant,renderer,profile,"--signed-layout-fixture",...(cut?["--source-cut"]:[])];const oracle=db.query("select ?1='layout' and ?2='react' and ?3='release' and ?4=1 ok").get(variant,renderer,profile,Number(cut)) as {ok:number};expect(Boolean(rootDevPlaygroundRequestV1(args))).toBe(Boolean(oracle.ok));}}finally{db.close()}
});

test("signed lifetime holds the listener through browser acceptance",async()=>{
 const source=readFileSync(new URL("../../🎮️playground/📸️prepared/🤝️layout-browser/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("lifetime.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="withPreparedLayoutBrowserLifetimeV1")!;
 const code=ts.transpileModule(node.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const events:string[]=[],fn=Function("withRequestedIssuedResourceControlV1","readPreparedLayoutHubOriginV1",code+";return withPreparedLayoutBrowserLifetimeV1")(async(_c:unknown,_n:number,body:Function)=>body({}), (origin:string)=>origin);
 await fn({},async(_c:unknown,start:Function)=>{events.push("browser");await start("http://127.0.0.1:6217",async()=>{events.push("accepted")});events.push("complete")},async(_o:string,ready:Function)=>{events.push("listener-open");await ready({},{});events.push("listener-close")});
 expect(events).toEqual(["browser","listener-open","accepted","listener-close","complete"]);
});

test("signed origin stays inside the owned cut wire schema",()=>{
 const base={version:1,kind:"cut",parent:1,nonce:"a".repeat(64),cut:{version:1,sourceRoot:"/cut",sourceDigest:"b".repeat(64)},overlayRoot:"/cut-overlay"},validate=new Ajv({strict:false}).compile(wire.definitions.Cut);
 for(const [origin,expected] of [["http://127.0.0.1:6217",true],["https://127.0.0.1:6217",false],["http://localhost:6217",false]]){const frame={...base,layoutHubOrigin:origin};expect(validate(frame)).toBe(expected);expect(validateJsonSchemaSubset(wire.definitions.Cut,frame).length===0).toBe(expected)}
});

test("signed release route is discoverable in both repository help languages",()=>{
 const registry=JSON.parse(readFileSync(new URL("../../../🗂️registry/🔣️.json",import.meta.url),"utf8"));const command=registry.commands.find((row:{id:string})=>row.id==="dev");expect(command).toBeDefined();for(const text of [command.synopsis,command.summary.en,command.summary.de])for(const token of ["--signed-layout-fixture","layout react release","source-cut"])expect(text).toContain(token);
});
