const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const _ = require(path.resolve("node_modules/lodash"));
const editor = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const read = file => JSON.parse(fs.readFileSync(path.join(editor, file), "utf8"));
const schema = "🫧️transient/🧬️schema/";
const mutations = schema + "🧬️mutations/";
const ajv = new Ajv({ strict: false });
ajv.addSchema(read(mutations + "✋️set-gesture/🧬️schema/🔣️.json"));
ajv.addSchema(read(mutations + "📄️set-waiting-page/🧬️schema/🔣️.json"));
const snapshot = ajv.compile(read(schema + "🔣️.json"));
const mutation = ajv.compile(read(mutations + "🔣️.json"));
for (const {id, before, mutation: op, after} of read("🫧️transient/🧪️tests/🧫️fixtures/🔣️.json").cases) {
  assert(snapshot(before), id + JSON.stringify(snapshot.errors));
  assert(mutation(op), id + JSON.stringify(mutation.errors));
  assert(snapshot(after), id + JSON.stringify(snapshot.errors));
  assert.deepEqual({ ...before, ...Object.values(op)[0] }, after);
}
assert(mutation({SetWaitingPage:{waitingPage:4294967295}}));
assert(!mutation({SetWaitingPage:{waitingPage:4294967296}}));
assert(!mutation({SetWaitingPage:{waitingPage:-1}}));
assert(!mutation({SetWaitingPage:{waitingPage:0.5}}));
assert(!mutation({SetWaitingPage:{waitingPage:0,held:[]}}));
assert(!snapshot({held:[],measure:[]}));

const layout = read("🧪️tests/🧫️fixtures/spatial-waiting-page-drop.json");
const pages = _.chunk(_.range(layout.quantity), 200);
assert(!pages[0].includes(layout.copy));
assert.equal(pages[layout.page][0], layout.copy);
assert.equal(pages.at(-1).length, 5);
assert.equal(_.chunk(_.without(_.range(layout.quantity), 0), 200)[layout.page][0], layout.copy + 1);
console.log("Ajv validated all local waiting-page events and snapshots. Lodash independently verified paged copy identities.");
