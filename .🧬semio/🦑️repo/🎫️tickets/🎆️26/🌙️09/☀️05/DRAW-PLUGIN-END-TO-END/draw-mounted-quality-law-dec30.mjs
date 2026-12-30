import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import test from "node:test";
const rows=JSON.parse(await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🧪️tests/🔣️quality.json',import.meta.url)));
function decide({visible,want,pending,running,blocked}) {
 if(want!==2048&&want!==3072)return "invalid";
 if(want<=visible)return pending||running?"cancel":"keep";
 if(pending)return "pending";if(running)return "running";if(blocked)return "blocked";return "start";
}
test("quality demand state law",()=>{for(const row of rows)assert.equal(decide(row),row.decision,JSON.stringify(row));});
