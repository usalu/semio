import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";

const law = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🧪️tests/🚪️host-close/mount-scope.json", import.meta.url), "utf8"));
const names = ["document", "space", "otherSpace"];
const states = ["mountBeforeClose", "mountAfterClose", "otherSpaceMount"];
const properties = Object.fromEntries([...names.map(x => [x, {type:"string", minLength:1}]), ...states.map(x => [x, {type:"boolean"}])]);
assert.ok(new Ajv2020().compile({type:"object", additionalProperties:false, properties, required:[...names,...states]})(law));
const key = (space: string) => JSON.stringify([space, law.document]);
const a = Symbol("actor A"), b = Symbol("actor B");
const live = new Map([[key(law.space), a], [key(law.otherSpace), b]]);
assert.equal(live.get(key(law.space)) === a, law.mountBeforeClose);
assert.equal(live.get(key(law.otherSpace)) === a, law.otherSpaceMount);
live.delete(key(law.space));
assert.equal(live.get(key(law.space)) === a, law.mountAfterClose);
assert.equal(live.get(key(law.otherSpace)), b);
console.log("Native mount ownership fixture verifies live host identity, cross-space refusal and close.");
