/** 🧪️ Independently checks the proposed localized caption and the rank example. */
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./legend-rank-help.fixture.json";
const schema = {type:"object",additionalProperties:false,required:["id","en","de","values","bands"],properties:{
  id:{const:"energy.model.3d.legend.rank-help"},en:{type:"string",minLength:1},de:{type:"string",minLength:1},
  values:{type:"array",items:{type:"number"},minItems:2},bands:{type:"array",items:{type:"integer",minimum:0,maximum:7},minItems:2},
}};
const validate = new Ajv({strict:true}).compile(schema);
assert(validate(fixture), JSON.stringify(validate.errors));
assert.notEqual(fixture.en, fixture.de);
for (const value of [fixture.en, fixture.de]) assert(Buffer.byteLength(value,"utf8") <= 512);
assert.equal(fixture.values.length, fixture.bands.length);
const db = new Database(":memory:");
db.exec("create table points (id integer primary key, value real not null)");
for (let i=0;i<fixture.values.length;i++) db.query("insert into points values (?,?)").run(i,fixture.values[i]!);
const rows = db.query(`with ranked as (select id, dense_rank() over (order by value)-1 as rank from points),
 spread as (select id,rank,max(rank) over () as last from ranked)
 select cast(round(rank*7.0/nullif(last,0)) as integer) as band from spread order by id`).all() as {band:number}[];
assert.deepEqual(rows.map(row=>row.band), fixture.bands);
const patch = await Bun.file(new URL("./legend-rank-help.patch",import.meta.url)).text();
for (const text of [fixture.en, fixture.de]) assert(patch.includes(text));
assert(patch.includes('if let Some((minimum, maximum)) = bounds {'));
assert(patch.includes('vec![CAPTION_NODE_ID, LEGEND_STRIP_NODE_ID, LEGEND_RANK_HELP_NODE_ID]'));
db.close();
console.log("Ajv accepts both bounded labels; SQLite independently confirms rank bands and ties");
