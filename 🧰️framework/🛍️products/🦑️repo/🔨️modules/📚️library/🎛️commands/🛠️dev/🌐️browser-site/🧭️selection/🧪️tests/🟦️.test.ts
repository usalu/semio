import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { nativeBrowserSiteSelectionV1 } from "../🟦️.ts";

test("native site selection preserves only exact authored arguments", () => {
 const db=new Database(":memory:"), validate=new Ajv().compile(schema);
 try {
  const oracle=db.query<{valid:number},[string]>(`
   WITH args AS (SELECT key, value FROM json_each(?1)), options AS (SELECT value FROM args WHERE key >= 5)
   SELECT CASE WHEN json_extract(?1,'$[0]')='repo' AND json_extract(?1,'$[1]')='dev'
    AND json_extract(?1,'$[2]')='browser-site' AND json_extract(?1,'$[3]') IN ('draw','stdio-gltf','stdio-ifc-4x3','raster') AND json_extract(?1,'$[4]')='release'
    AND (SELECT count(*) FROM options WHERE value='--compiler-placement=repository')<=1
    AND (SELECT count(*) FROM options WHERE substr(value,1,19)='--component-source=')<=1
    AND (SELECT count(*) FROM options WHERE instr(value,'--frontend-source=')=1)<=1
    AND NOT (EXISTS (SELECT 1 FROM options WHERE instr(value,'--frontend-source=')=1)
      AND (NOT EXISTS (SELECT 1 FROM options WHERE instr(value,'--component-source=')=1)
        OR EXISTS (SELECT 1 FROM options WHERE value='--pages-release' OR instr(value,'--dependency-metadata=')=1)))

    AND (SELECT count(*) FROM options WHERE value IN ('--dependency-metadata=hub','--dependency-metadata=framework','--dependency-metadata=workspace'))<=1
    AND (NOT EXISTS (SELECT 1 FROM options WHERE value='--dependency-metadata=hub') OR EXISTS (SELECT 1 FROM options WHERE substr(value,1,19)='--component-source='))
    AND NOT (EXISTS (SELECT 1 FROM options WHERE value IN ('--dependency-metadata=framework','--dependency-metadata=workspace')) AND EXISTS (SELECT 1 FROM options WHERE substr(value,1,19)='--component-source='))
    AND NOT (EXISTS (SELECT 1 FROM options WHERE substr(value,1,22)='--dependency-metadata=') AND EXISTS (SELECT 1 FROM options WHERE value='--compiler-placement=repository'))
    AND (SELECT count(*) FROM options WHERE value='--pages-release')<=1
    AND (NOT EXISTS (SELECT 1 FROM options WHERE value='--pages-release') OR json_extract(?1,'$[3]') IN ('draw','stdio-gltf','stdio-ifc-4x3'))
    AND NOT (EXISTS (SELECT 1 FROM options WHERE value='--pages-release') AND EXISTS (SELECT 1 FROM options WHERE substr(value,1,22)='--dependency-metadata='))
    AND NOT EXISTS (SELECT 1 FROM options WHERE value NOT IN ('--compiler-placement=repository','--pages-release','--dependency-metadata=hub','--dependency-metadata=framework','--dependency-metadata=workspace') AND NOT (substr(value,1,19)='--component-source=' AND length(substr(value,20))=64 AND substr(value,20) NOT GLOB '*[^a-f0-9]*') AND NOT (substr(value,1,18)='--frontend-source=' AND length(substr(value,19))=64 AND substr(value,19) NOT GLOB '*[^a-f0-9]*'))
    THEN 1 ELSE 0 END valid`);
  for(const row of fixture){const result=nativeBrowserSiteSelectionV1(row.args);expect(oracle.get(JSON.stringify(row.args))?.valid).toBe(row.expected===null?0:1);expect(result??null).toEqual(row.expected);if(result)expect(validate(result)).toBe(true);}
 }finally{db.close();}
});

test("the native site stages Pages only with the held core observations",async()=>{
 const ts=await import("typescript");
 const source=await Bun.file(new URL("../../🏗️run/🟦️.ts",import.meta.url)).text();
 const parsed=ts.createSourceFile("browser-site.ts",source,ts.ScriptTarget.Latest,true);
 const calls: import("typescript").CallExpression[]=[];
 const visit=(node:import("typescript").Node)=>{
  if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="stageNativeLocalSiteCandidateV1")calls.push(node);
  ts.forEachChild(node,visit);
 };
 visit(parsed);
 expect(calls).toHaveLength(1);
 const pages=calls[0]?.arguments[7];
 if(pages===undefined||!ts.isConditionalExpression(pages))throw Error("Pages candidate is missing its native staging selection");
 expect(pages.condition.getText(parsed)).toBe("selection.pagesRelease");
 expect(pages.whenFalse.getText(parsed)).toBe("undefined");
 if(!ts.isObjectLiteralExpression(pages.whenTrue))throw Error("Pages candidate requires held core input");
 expect(pages.whenTrue.properties.map(property=>property.getText(parsed).replace(/\s/gu,""))).toEqual(["cores:nativeCores","startup:nativeStartup!"]);
});

test("IFC Pages requests go through the native candidate owner",async()=>{
 const {routeNativeBrowserSiteV1}=await import("../../🚪️entry/🟦️.ts");
 const row=fixture.find(candidate=>candidate.args[3]==="stdio-ifc-4x3"&&candidate.args.includes("--pages-release"))!;
 const staged=Object.freeze({receipt:"candidate"});
 const metadata=async()=>{throw Error("Pages invoked dependency metadata");};
 const candidate=async()=>staged;
 await expect(routeNativeBrowserSiteV1(row.args,metadata,candidate)).resolves.toBe(staged);
 await expect(routeNativeBrowserSiteV1([...row.args,"--dependency-metadata=workspace"],metadata,candidate)).rejects.toThrow("Exact native site command required");
});
