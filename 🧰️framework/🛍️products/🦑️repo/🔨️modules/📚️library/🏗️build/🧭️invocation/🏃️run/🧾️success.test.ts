import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";

test("task recording commands match the planned execution commands",()=>{
 const producer=readFileSync(new URL("./🧾️success.ts",import.meta.url),"utf8"),consumer=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),db=new Database(":memory:");
 expect(producer).toMatch(/export const TASK_RECORDING_COMMANDS_V1/);
 expect(consumer).toMatch(/import\s*\{[^}]*TASK_RECORDING_COMMANDS_V1[^}]*\}\s*from\s*["']\.\/🧾️success\.ts["']/u);
 const names=[...producer.matchAll(/"(run-many|affected|run)"/g)].map(row=>row[1]);
 expect(names.slice(0,3)).toEqual((db.query("select 'run' as name union all select 'run-many' union all select 'affected'").all() as {name:string}[]).map(row=>row.name));db.close();
});
