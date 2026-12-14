import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {nativeRepoLayoutV1} from "../✅️verification/🟨️.mjs";

test("native installation verification loads canonical cross-platform layout",()=>{
 const db=new Database(":memory:"),query=db.query("SELECT CASE WHEN ?1='win32' THEN ?3||'\\Semio\\repo\\bin\\repo.exe' ELSE ?2||'/.local/bin/repo' END executable");
 try{for(const row of fixture.cases){const actual=nativeRepoLayoutV1(row.platform,row.home,row.localAppData),oracle=query.get(row.platform,row.home,row.localAppData) as {executable:string};expect(actual.directory).toBe(row.directory);expect(actual.executable).toBe(row.executable);expect(actual.executable).toBe(oracle.executable);}}finally{db.close();}
});
