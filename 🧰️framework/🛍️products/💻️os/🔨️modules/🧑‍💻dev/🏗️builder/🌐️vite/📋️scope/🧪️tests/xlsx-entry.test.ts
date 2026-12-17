import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./xlsx-entry.json" with {type:"json"};
import {selectScopedBrowserEntryV1} from "../🟦️.ts";
test("authenticated XLSX scope alone selects the no-Puzzle entry",()=>{const db=new Database(":memory:"),scope={variant:"s",sourceCutComponent:"xlsx",browserEntry:"scoped"};try{for(const row of fixture){const oracle=(db.query("select case when ?1='s' and ?2='xlsx' then 'scoped' else 'ordinary' end result").get(row.variant,row.scope) as {result:string}).result;expect(oracle).toBe(row.expected);expect(selectScopedBrowserEntryV1("ordinary",scope,row.variant,{sourceCutComponent:row.scope})).toBe(oracle);}const entry=readFileSync("✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/📕️xlsx.ts","utf8"),boot=readFileSync("✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🧩️boot.ts","utf8");expect(entry).not.toContain("puzzle");expect(boot).not.toContain("@semio-tech/puzzle");expect(entry).toContain("bootGisDevelopment([])");}finally{db.close();}});
