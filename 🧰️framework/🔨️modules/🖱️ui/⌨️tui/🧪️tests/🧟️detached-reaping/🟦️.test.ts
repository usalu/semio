import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
const rows=readFileSync(new URL("./🔣️.csv",import.meta.url),"utf8").trim().split("\n").slice(1).map(row=>row.split(",").map(Number));
test("detached child counts agree with the independent SQLite count",()=>{
 const db=new Database(":memory:");
 try{const count=db.query("WITH RECURSIVE children(n) AS (SELECT 1 WHERE ? > 0 UNION ALL SELECT n+1 FROM children WHERE n < ?) SELECT count(*) AS reaped FROM children");for(const [children,reaped] of rows)expect((count.get(children,children) as {reaped:number}).reaped).toBe(reaped);}finally{db.close();}
});
