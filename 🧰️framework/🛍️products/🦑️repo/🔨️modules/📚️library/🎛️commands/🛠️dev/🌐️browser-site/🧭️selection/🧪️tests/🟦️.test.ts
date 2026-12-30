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
    AND json_extract(?1,'$[2]')='browser-site' AND json_extract(?1,'$[3]')='draw' AND json_extract(?1,'$[4]')='release'
    AND (SELECT count(*) FROM options WHERE value='--compiler-placement=repository')<=1
    AND (SELECT count(*) FROM options WHERE substr(value,1,19)='--component-source=')<=1
    AND (SELECT count(*) FROM options WHERE value IN ('--dependency-metadata=hub','--dependency-metadata=framework','--dependency-metadata=workspace'))<=1
    AND (NOT EXISTS (SELECT 1 FROM options WHERE value='--dependency-metadata=hub') OR EXISTS (SELECT 1 FROM options WHERE substr(value,1,19)='--component-source='))
    AND NOT (EXISTS (SELECT 1 FROM options WHERE value IN ('--dependency-metadata=framework','--dependency-metadata=workspace')) AND EXISTS (SELECT 1 FROM options WHERE substr(value,1,19)='--component-source='))
    AND NOT (EXISTS (SELECT 1 FROM options WHERE substr(value,1,22)='--dependency-metadata=') AND EXISTS (SELECT 1 FROM options WHERE value='--compiler-placement=repository'))
    AND NOT EXISTS (SELECT 1 FROM options WHERE value NOT IN ('--compiler-placement=repository','--dependency-metadata=hub','--dependency-metadata=framework','--dependency-metadata=workspace') AND NOT (substr(value,1,19)='--component-source=' AND length(substr(value,20))=64 AND substr(value,20) NOT GLOB '*[^a-f0-9]*'))
    THEN 1 ELSE 0 END valid`);
  for(const row of fixture){const result=nativeBrowserSiteSelectionV1(row.args);expect(oracle.get(JSON.stringify(row.args))?.valid).toBe(row.expected===null?0:1);expect(result??null).toEqual(row.expected);if(result)expect(validate(result)).toBe(true);}
 }finally{db.close();}
});
