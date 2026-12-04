import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./cad-refused-import-scene.json" with {type:"json"};
import schema from "./cad-refused-import-scene-schema.json" with {type:"json"};
import {cadRefusedImportSceneUnchangedV1} from "./cad-refused-import-scene.ts";

test("refused or cancelled import preserves visible scene identities and transforms",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:"),q=db.query("SELECT json_array_length(?1) > 0 AND json(?1) = json(?2) AS accepted");
 for(const row of rows){const oracle=q.get(JSON.stringify(row.before),JSON.stringify(row.after)) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);expect(cadRefusedImportSceneUnchangedV1(row.before,row.after),row.name).toBe(row.accepted);}
 db.close();
});

test("negative import observations include mesh geometry",()=>{
 const source=readFileSync(new URL("./cad-journey-io.ts",import.meta.url),"utf8");
 const start=source.indexOf("if (cadNegativeScenarioIncludes(scenario, \"dwg\")) await run");
 expect(start).toBeGreaterThan(0);
 const negative=source.slice(start,source.indexOf("} finally",start));
 expect(negative.match(/sceneInstances\(new Set\(\)\)/g)?.length).toBe(11);
 expect(negative).not.toContain("sceneInstances()");
});
