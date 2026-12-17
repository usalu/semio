import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./unit-trace-cases.json";
import {unitTraceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts";

test("trace projection preserves key inputs and agrees with SQLite",()=>{
 const db=new Database(":memory:");try{for(const row of rows){const args=[...row.args],environment=row.environment.map(([a,b])=>[a!,b!] as [string,string]),result=unitTraceV1(args,environment,row.platform??undefined);const oracle=db.query("select json_object('args',json(?1),'environment',json(?2)) as result").get(JSON.stringify(args),JSON.stringify(environment)) as {result:string};expect(result).toEqual(row.expected);expect({...result,platform:undefined}).toEqual({...JSON.parse(oracle.result),platform:undefined});args.push("later");environment.push(["later","later"]);expect(result).toEqual(row.expected);}}finally{db.close();}
});
