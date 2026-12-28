import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import cases from "./🔣️const-defaults.json" with {type:"json"};
test("PDF value defaults are constant expressions with their authored values",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const source=readFileSync(new URL("../"+row.module+"/🦀️.rs",import.meta.url),"utf8"),pattern=new RegExp("(?:pub\\(super\\)\\s+)?const\\s+fn\\s+"+row.function+"\\s*\\(\\)\\s*->\\s*[^\\{]+\\{\\s*([^\\s}]+)\\s*\\}");const match=pattern.exec(source);expect(match?.[1],row.module+":"+row.function).toBe(row.value);expect((db.query("select ?1 = ?2 as same").get(match?.[1]??"",row.value) as {same:number}).same).toBe(1)}}finally{db.close()}
});
