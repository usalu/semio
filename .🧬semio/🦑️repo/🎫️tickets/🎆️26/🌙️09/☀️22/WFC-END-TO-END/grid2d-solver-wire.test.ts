import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
const root="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const read=(path:string)=>JSON.parse(readFileSync(root+path,"utf8"));
test("solver fixture and native wire bridge conversions agree",()=>{
 const base="🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-solver/🎛️retunes-the-solve/",mutation=read(base+"🦠️mutation/🔣️.json").ChangeSolver,before=read(base+"📸️snapshot/⬅️before/🔣️.json"),after=read(base+"📸️snapshot/➡️after/🔣️.json"),schema=read("🧬️schema/📸️snapshot/🔣️.json"),valid=new Ajv({strict:false}).compile(schema.properties.solver),db=new Database(":memory:");
 try{expect(valid(before.solver)).toBe(true);expect(valid(after.solver)).toBe(true);expect(valid(mutation)).toBe(true);const row=db.query("SELECT json_set(?1, ?2, json(?3)) AS result").get(JSON.stringify(before),"$.solver",JSON.stringify(mutation)) as {result:string};expect(JSON.parse(row.result)).toEqual(after);
 const text=readFileSync(root+"🚪️io/📝️text/🧬️mutations/🦀️.rs","utf8"),binary=readFileSync(root+"🚪️io/💾️binary/🧬️mutations/🛬️original/🦀️.rs","utf8");expect(text).toContain("Grid2dMutation::ChangeSolver(change) => Grid2dOperationDsl::ChangeSolver { solver: change.settings() }");expect(text).toContain("Grid2dMutation::ChangeSolver(ChangeSolver::from(solver))");expect(binary).toContain("Grid2dMutation::ChangeSolver(ChangeSolver::from(solver))");}finally{db.close();}
});
