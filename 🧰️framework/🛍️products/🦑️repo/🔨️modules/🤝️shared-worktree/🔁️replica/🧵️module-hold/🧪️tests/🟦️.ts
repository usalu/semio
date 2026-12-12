/** 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json`, the same file the Rust test reads, and checks the parser against the TypeScript compiler when it is installed.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {MODULE_HOLD_POLICY_V1,ModuleHoldV1,moduleCandidatesV1,moduleEligibleV1,parseModuleV1,syntaxErrorV1} from "../🟦️.ts";

test("the fixture is closed against the schema",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
});

test("every source of the fixture yields its exports, open flag and imports",()=>{
 for(const row of fixture.parse){
  const facts=parseModuleV1(row.source);
  expect({name:row.name,exports:facts.exports,open:facts.open,imports:facts.imports}).toEqual({name:row.name,exports:row.exports,open:row.open,imports:row.imports});
 }
});

test("every import specifier of the fixture resolves to its candidate paths",()=>{
 for(const row of fixture.candidates)expect(moduleCandidatesV1(row.importer,row.spec)).toEqual(row.paths);
});

type StepV1=Readonly<{op:string;path:string;source?:string;now?:number;exists?:readonly string[];decision?:unknown;findings?:unknown}>;

test("every case of the fixture gives the decisions and findings of the module hold",()=>{
 for(const row of fixture.cases){
  const hold=new ModuleHoldV1();
  (row.steps as readonly StepV1[]).forEach((step,index)=>{
   const label=`${row.name} step ${index}`;
   if(step.op==="findings"){expect(hold.findings("o",step.now!),label).toEqual(step.findings as never);return;}
   if(step.op==="syntax"){expect(hold.decideSyntax(step.path,syntaxErrorV1(step.path,step.source!),step.now!),label).toEqual(step.decision as never);return;}
   if(step.op==="delete"){const there=new Set(step.exists);expect(hold.decideDelete(step.path,path=>there.has(path),step.now!),label).toEqual(step.decision as never);return;}
   const facts=parseModuleV1(step.source!);
   if(step.op==="observe"){hold.index.observe(step.path,facts);return;}
   if(step.op==="publish"){hold.index.observe(step.path,facts);hold.index.commit(step.path,facts);return;}
   const exists=new Set(step.exists);
   expect(hold.decide(step.path,facts,path=>exists.has(path),step.now!),label).toEqual(step.decision as never);
  });
 }
});

test("the probes of a module are its import candidates and its importers",()=>{
 const hold=new ModuleHoldV1();
 hold.index.observe("user.ts",parseModuleV1('import {a} from "./lib.ts";'));
 const facts=parseModuleV1('import {b} from "./dep.js";');
 expect([...hold.index.probes("lib.ts",facts)].sort()).toEqual(["dep.js","dep.ts","dep.tsx","user.ts"]);
});

test("only modules of the policy extensions and size are read",()=>{
 expect(moduleEligibleV1("a/🟦️.ts",10)).toBe(true);
 expect(moduleEligibleV1("a/🦀️.rs",10)).toBe(false);
 expect(moduleEligibleV1("a/x.ts",MODULE_HOLD_POLICY_V1.maximumBytes+1)).toBe(false);
 expect(moduleEligibleV1("a/node_modules/x/y.js",10)).toBe(false);
});

test("a hold of the policy bound is the one the schema declares",()=>{
 expect(MODULE_HOLD_POLICY_V1.holdMilliseconds).toBe(120000);
});

test("the parser agrees with the TypeScript compiler about the exports of the fixture sources",async()=>{
 const ts=await import("typescript").then(module=>module.default??module,()=>undefined);
 if(ts===undefined)return;
 for(const row of fixture.parse){
  if(row.open||row.name.startsWith("comments"))continue;
  const file=ts.createSourceFile("x.ts",row.source,ts.ScriptTarget.Latest,true);
  const names=new Set<string>();
  for(const statement of file.statements){
   const modifiers=ts.canHaveModifiers(statement)?ts.getModifiers(statement)??[]:[];
   const exported=modifiers.some(item=>item.kind===ts.SyntaxKind.ExportKeyword),isDefault=modifiers.some(item=>item.kind===ts.SyntaxKind.DefaultKeyword);
   if(ts.isExportDeclaration(statement)&&statement.exportClause!==undefined&&ts.isNamedExports(statement.exportClause))for(const element of statement.exportClause.elements)names.add(element.name.text);
   else if(exported&&isDefault)names.add("default");
   else if(exported&&ts.isVariableStatement(statement)){for(const declaration of statement.declarationList.declarations)if(ts.isIdentifier(declaration.name))names.add(declaration.name.text);}
   else if(exported&&"name" in statement&&statement.name!==undefined&&ts.isIdentifier(statement.name as never))names.add((statement.name as {text:string}).text);
  }
  expect([...names].sort(),row.name).toEqual(row.exports);
 }
});

test("every source of the syntax fixture gives its error, the same text the Rust scan gives",()=>{
 for(const row of fixture.syntax)expect(syntaxErrorV1(row.path,row.source),row.name).toBe(row.error);
});

test("the Bun transpiler is the second opinion for a script the scan accepts",()=>{
 expect(syntaxErrorV1("a.ts","const = 1;\n")).toBe("invalid-syntax");
 expect(syntaxErrorV1("a.ts","export const a:number=1;\n")).toBeNull();
 expect(syntaxErrorV1("a.tsx","export const a=<div>{1}</div>;\n")).toBeNull();
});
