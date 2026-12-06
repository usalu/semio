import Ajv from "ajv";
import assert from "node:assert/strict";
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧬️schema/graph-plan.json" with {type:"json"};
import vectors from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/graph-plan-wire.json" with {type:"json"};
import bounds from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/graph-paid.json" with {type:"json"};
import {Database} from "bun:sqlite";

const ajv=new Ajv({strict:false}).addSchema(schema);
for(const row of vectors)assert.equal(ajv.validate(schema.$id+"#/definitions/"+row.definition,row.value),row.valid);
using database=new Database(":memory:");
const check=database.query("select $paid between coalesce($floor,$minimum,$asked) and $asked and $asked > 0 and coalesce($minimum,$asked) between 1 and $asked and ($floor is null or $minimum is not null and $floor between 1 and $minimum) valid");
for(const row of bounds)assert.equal((check.get({$paid:row.paid,$floor:row.floor,$minimum:row.minimum,$asked:row.asked}) as {valid:number}).valid===1,row.accepted);
console.log(vectors.length+" wire shapes and "+bounds.length+" paid bounds agree with Ajv and SQLite");
