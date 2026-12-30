import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-object-clear-expression.schema.json";
import vectors from "./ifc-object-clear-expression-cases.json";
assert.equal(new Ajv({strict:true}).compile(schema)(vectors),true);
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const moduleAt=(path:string)=>import(pathToFileURL(resolve(base,path)).href);
const v=await moduleAt("🔖️4x3/🪆️subsets/✳️any/🧬️schema/⚖️validation/index.ts");
const catalogs={IFC4:(await moduleAt("4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts")).ifc4Catalog,IFC2X3:(await moduleAt("🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts")).ifc2x3Catalog};
for(const row of vectors.cases){
 const cat=catalogs[row.edition as keyof typeof catalogs],sources=cat.entities[row.entity].whereRules.filter((s:string)=>s.split(":",1)[0].trim().toUpperCase()===row.rule.toUpperCase());assert.equal(sources.length,1);
 const parser=new v.ExpressParser(sources[0]),rule=parser.rule(row.entity);parser.done();
 const fields=new Map<string,any>([["PREDEFINEDTYPE",row.predefined===null?{kind:"unknown"}:{kind:"enum",value:row.predefined}],["OBJECTTYPE",row.objectType===null?{kind:"unknown"}:{kind:"string",value:row.objectType}]]);
 const self={kind:"entity",identity:1n,types:[row.entity,"IFCOBJECT"],fields};
 const actual=await new v.ExpressEvaluator().evaluate(rule.expression,new Map([["SELF",self]]));
 const independentlyComputed=row.predefined===null||row.predefined!=="USERDEFINED"||row.objectType!==null;
 assert.equal(independentlyComputed,row.expected);assert.equal(actual.kind,"logical");assert.equal(actual.value,String(row.expected));
 console.log(JSON.stringify({edition:row.edition,rule:row.rule,predefined:row.predefined,present:row.objectType!==null,result:actual.value}));
}
