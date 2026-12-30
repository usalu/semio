import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import rows from "./copy-source-guard.json" with {type:"json"};
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/",paths={shell:root+"📚️DocumentLibrary/🪝️shell/🟦️.tsx",scope:root+"🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"};
test("the live shell keeps its authored copy and recovery handoff",()=>{const db=new Database(":memory:");try{for(const row of rows){const source=readFileSync(paths[row.file as keyof typeof paths],"utf8");const oracle=db.query("select (select count(*) from json_each(?1) where instr(?3,value)=0)+(select count(*) from json_each(?2) where instr(?3,value)>0) failures").get(JSON.stringify(row.required),JSON.stringify(row.forbidden),source) as {failures:number};expect(oracle.failures,row.file).toBe(0);}}finally{db.close();}});
