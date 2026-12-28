import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./vite-variant-fixture.json";
const schema={"type":"object","additionalProperties":false,"required":["version","variants"],"properties":{"version":{"const":1},"variants":{"type":"array","minItems":2,"items":{"type":"object","additionalProperties":false,"required":["id","directory","binding","properties"],"properties":{"id":{"type":"string"},"directory":{"type":"string"},"binding":{"type":"string"},"properties":{"type":"array","items":{"type":"string"}}}}}}};
test("release configurations preserve the authored asset and engine contract",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 for(const row of fixture.variants){
  const dir=join(process.cwd(),row.directory,"🏗️builder/🌐️vite");
  const release=ts.createSourceFile("release.ts",readFileSync(join(dir,"📦️release.ts"),"utf8"),ts.ScriptTarget.Latest,true);
  const imports=release.statements.filter(ts.isImportDeclaration).map(n=>n.moduleSpecifier.getText(release));
  expect(imports.some(x=>x.includes("🏗️builder/🌐️vite/📦️release.ts"))).toBe(true);
  expect(imports.some(x=>x.includes("🧩️common.ts"))).toBe(true);
  expect(release.getText()).toContain(row.binding);
  const common=ts.createSourceFile("common.ts",readFileSync(join(dir,"🧩️common.ts"),"utf8"),ts.ScriptTarget.Latest,true);
  let objects:ts.ObjectLiteralExpression[]=[];
  const walk=(n:ts.Node)=>{if(ts.isObjectLiteralExpression(n))objects.push(n);ts.forEachChild(n,walk)};walk(common);
  const object=objects.find(o=>row.properties.every(k=>o.properties.some(p=>p.name?.getText(common)===k)));
  expect(object).toBeDefined();
  const values=Object.fromEntries(object!.properties.filter(ts.isPropertyAssignment).map(p=>[p.name.getText(common),p.initializer.getText(common)]));
  expect(values.inventory).toBe("specificOsDevBuildInventoryV1()");
  expect(values.brands).toBe("[]");
  expect(values.engines).toBe("site.engines");
  expect(values.referencedAssets).toBe("true");
  expect(values.browserSessionFactories).toBe(row.id==="lowpoly"?"[]":"contribution.browserSessionFactories");
  expect(values.browserEntry).toContain("contribution.browserEntry");
 }
});