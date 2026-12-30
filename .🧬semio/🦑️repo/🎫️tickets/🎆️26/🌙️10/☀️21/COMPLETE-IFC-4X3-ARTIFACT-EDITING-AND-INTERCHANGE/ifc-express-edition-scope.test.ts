import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-express-edition-scope.schema.json";
import vectors from "./ifc-express-edition-scope-cases.json";
import { captureEnumField,captureOwnedEnumField,captureOwnedIfc4EnumField } from "./ifc-express-edition-snapshot.ts";
if (process.env.IFC_EXPRESS_EDITION_PATCH === "1") {
  const { plugin } = await import("bun");
  const patch = await readFile(new URL("./ifc-express-edition.patch", import.meta.url), "utf8");
  plugin({ name: "description-owner-ticket-patch", setup(build) {
    build.onLoad({ filter: /evaluator\.ts$/u }, async args => {
      const marker = `--- a/${args.path.replace(process.cwd() + "/", "")}\n`;
      const start = patch.indexOf(marker);
      if (start < 0) return undefined;
      const end = patch.indexOf("\n--- a/", start + marker.length);
      const chunk = patch.slice(start, end < 0 ? undefined : end + 1).split("\n");
      const source = (await readFile(args.path, "utf8")).split("\n");
      const out: string[] = []; let cursor = 0, index = 2;
      while (index < chunk.length && chunk[index]) {
        const match = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(chunk[index++]!);
        if (!match) throw Error("bad owner patch hunk");
        const at = Number(match[1]) - 1;
        out.push(...source.slice(cursor, at)); cursor = at;
        while (index < chunk.length && !chunk[index]!.startsWith("@@ ")) {
          const line = chunk[index++]!;
          if (!line && index === chunk.length) break;
          const tag = line[0], body = line.slice(1);
          if (tag === " " || tag === "-") {
            if (source[cursor++] !== body) throw Error("owner patch preimage mismatch");
          }
          if (tag === " " || tag === "+") out.push(body);
          if (tag !== " " && tag !== "-" && tag !== "+") throw Error("bad owner patch line");
        }
      }
      out.push(...source.slice(cursor));
      return { contents: out.join("\n"), loader: "ts" };
    });
  }});
}

const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const moduleAt=(path:string)=>import(pathToFileURL(resolve(base,path)).href);
test("earlier edition enum references resolve from decoded snapshot and selected catalog",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true);
 const codec=await moduleAt("🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts"),catalog=await moduleAt("🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts"),other=await moduleAt("🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts"),engine=await moduleAt("🔖️4x3/🪆️subsets/✳️any/🧬️schema/⚖️validation/index.ts");
 const baseline=engine.parseExpressExpression("IFCBEAMTYPEENUM.USERDEFINED = IFCBEAMTYPEENUM.USERDEFINED");
 expect((await new engine.ExpressEvaluator().evaluate(baseline)).value).toBe("true");
 const original=await readFile(vectors.fixture,"utf8"),marker=/ENDSEC;\s*END-ISO-10303-21;/u;expect((original.match(marker)??[]).length).toBe(1);
 const source=original.replace(marker,vectors.records.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;"),snapshot=codec.decodeIfc2x3(source);
 const ownerModule=await moduleAt("🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),owner=new ownerModule.Ifc2x3NameOwner(snapshot);
 let capturedRevision="";
 for(const row of vectors.cases){
  expect(other.ifc4x3Catalog.types[row.enumType]).toBeUndefined();
  const captured=captureOwnedEnumField(owner,catalog.ifc2x3Catalog,catalog.ifc2x3AttributeDeclarations,BigInt(row.id),row.entity,row.field,row.enumType);
  capturedRevision=captured.revision;expect(Object.isFrozen(captured)).toBe(true);
  expect(captured.value).toBe(row.sourceValue);expect(captured.types).toContain(row.entity);
  const self={kind:"entity",identity:captured.id,types:captured.types,fields:new Map([[captured.field,{kind:"enum",value:captured.value}]])};
  const expression=engine.parseExpressExpression(`${row.field} = ${row.enumType}.${row.enumValue}`);
  const scoped=()=>new Map([["SELF",self]]);
  const expected=captured.value===row.enumValue;expect(expected).toBe(row.expected);
  const evaluator=new engine.ExpressEvaluator(undefined,{},undefined,undefined,catalog.ifc2x3Catalog);
  expect(evaluator.ancestry(row.entity)).toEqual(captured.types);
  const typeExpression=engine.parseExpressExpression(`'IFC2X3.${row.entity}' IN TYPEOF(SELF)`);
  expect((await evaluator.evaluate(typeExpression,scoped())).value).toBe("true");
  const result=await evaluator.evaluate(expression,scoped());
  expect(result.kind).toBe("logical");expect(result.value).toBe(String(expected));
  const negative=engine.parseExpressExpression(`${row.field} = ${row.enumType}.NOTDEFINED`);
  expect((await evaluator.evaluate(negative,scoped())).value).toBe(String(captured.value==="NOTDEFINED"));
  await expect(new engine.ExpressEvaluator().evaluate(expression,scoped())).rejects.toThrow();
  expect(()=>captureEnumField(snapshot,catalog.ifc2x3Catalog,catalog.ifc2x3AttributeDeclarations,BigInt(row.id),row.entity,row.field,"IFCLABEL")).toThrow();
 }
 const first=vectors.cases[0]!,duplicate=snapshot.document.instances.find((x:any)=>x.id===BigInt(first.id));
 const ambiguous={document:{instances:[...snapshot.document.instances,duplicate]}};
 expect(()=>captureEnumField(ambiguous,catalog.ifc2x3Catalog,catalog.ifc2x3AttributeDeclarations,BigInt(first.id),first.entity,first.field,first.enumType)).toThrow();
 let reads=0;const racing={get revision(){return String(++reads);},snapshot:()=>snapshot};
 expect(()=>captureOwnedEnumField(racing,catalog.ifc2x3Catalog,catalog.ifc2x3AttributeDeclarations,BigInt(first.id),first.entity,first.field,first.enumType)).toThrow();
 owner.setName(owner.revision,13n,"Changed project");expect(owner.revision).not.toBe(capturedRevision);
 const codec4=await moduleAt("4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts"),catalog4=await moduleAt("4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts"),owner4module=await moduleAt("4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts");
 const fixture4=resolve(base,"4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/polygonal-face-tessellation.ifc"),owner4=new owner4module.Ifc4NameOwner(codec4.decodeIfc4(await readFile(fixture4,"utf8")));
 const captured4=captureOwnedIfc4EnumField(owner4,catalog4.ifc4Catalog,catalog4.ifc4AttributeDeclarations,30n,"IFCBUILDINGELEMENTPROXY","PredefinedType","IFCBUILDINGELEMENTPROXYTYPEENUM");
 expect(captured4.value).toBe("NOTDEFINED");
 const self4={kind:"entity",identity:captured4.id,types:captured4.types,fields:new Map([[captured4.field,{kind:"enum",value:captured4.value}]])};
 const expr4=engine.parseExpressExpression("PredefinedType = IfcBuildingElementProxyTypeEnum.NOTDEFINED");
 expect((await new engine.ExpressEvaluator(undefined,{},undefined,undefined,catalog4.ifc4Catalog).evaluate(expr4,new Map([["SELF",self4]]))).value).toBe("true");
});
