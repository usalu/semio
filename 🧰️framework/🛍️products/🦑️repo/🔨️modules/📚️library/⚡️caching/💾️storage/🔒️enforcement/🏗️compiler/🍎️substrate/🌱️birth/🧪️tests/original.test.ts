/** 🔠️ Law: an original compiler backend can serve when its case sensitivity has been established. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./original.json" with {type:"json"};
import {originalCompilerCanServeV1} from "../🛠️setup.ts";

test("original compiler usability agrees with SQLite",()=>{
 const db=new Database(":memory:"),oracle=db.query("SELECT (?1 IN ('directory-partition', 'mounted-image') AND ?2 = 'sensitive') OR (?1 = 'directory-partition' AND ?2 IS NULL AND ?3) AS usable");
 for(const row of rows)expect(originalCompilerCanServeV1(row.backend,row.mode === null ? undefined : row.mode as "sensitive" | "fold-safe",row.parentSensitive), JSON.stringify(row)).toBe(Boolean((oracle.get(row.backend,row.mode,Number(row.parentSensitive)) as {usable:number}).usable));
 db.close();
});
