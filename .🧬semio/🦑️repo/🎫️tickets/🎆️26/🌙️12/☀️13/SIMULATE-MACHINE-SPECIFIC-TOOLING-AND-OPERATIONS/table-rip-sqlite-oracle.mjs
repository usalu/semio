import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { plannedEdits } from "./stage-table-rip-sql-ts.mjs";
const schema=plannedEdits.find(([p])=>p.endsWith("🗄️.sql"))[2],db=new Database(":memory:",{safeIntegers:true});
db.exec(schema);
const measure=db.query("PRAGMA table_info(process3_measure_table_rip)").all(),recipe=db.query("PRAGMA table_info(process3_recipe_table_rip)").all();
assert.equal(measure.length,71);assert.equal(recipe.length,21);
const columns=measure.map(row=>row.name),words=[0n,1n,BigInt.asIntN(64,0x8000000000000000n),BigInt.asIntN(64,0x7ff8000000000042n),BigInt.asIntN(64,0x7ff0000000000000n)];
const sql="INSERT INTO process3_measure_table_rip VALUES ("+columns.map(()=>"?").join(",")+")",insert=db.prepare(sql);
for(const [id,word] of words.entries()){
 const values=[BigInt(id+1),1n,...Array(23).fill(null),...Array.from({length:23},()=>[word,"nan"]).flat()];
 insert.run(...values);const got=db.query("SELECT * FROM process3_measure_table_rip WHERE id=?").get(BigInt(id+1));
 for(const name of columns.filter(x=>x.endsWith("_ieee754_bits")))assert.equal(got[name],word,name);
}
const recipeValues=[1n,1n,...Array.from({length:19},(_,i)=>"setting-"+i)];
db.prepare("INSERT INTO process3_recipe_table_rip VALUES ("+recipeValues.map(()=>"?").join(",")+")").run(...recipeValues);
const got=db.query("SELECT * FROM process3_recipe_table_rip").get();for(let i=2;i<recipe.length;i++)assert.equal(got[recipe[i].name],recipeValues[i]);
db.close();console.log("SQLite independently preserved 23 word columns and 19 recipe bindings.");
