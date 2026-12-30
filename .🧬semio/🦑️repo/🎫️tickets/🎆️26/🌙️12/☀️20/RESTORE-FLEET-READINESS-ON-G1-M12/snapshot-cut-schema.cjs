/** 🔣 Validate retained snapshot rows and cursor metadata against the journal schema. */
const {readFileSync} = require("node:fs");
const {join} = require("node:path");
const Ajv = require("ajv");

const contract = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json";
const schema = JSON.parse(readFileSync(contract, "utf8"));
const validate = new Ajv({allErrors: true}).compile({definitions: schema.definitions, $ref: "#/definitions/Snapshot"});
const receipt = JSON.parse(readFileSync(join(__dirname, "🗑️generated", "snapshot-cut-scope.json"), "utf8"));
const rows = Object.entries(receipt.rows);
const manifest = Object.fromEntries(rows.filter(([, entry]) => entry !== null));
if (rows.length !== 42) throw Error("Unexpected scoped path count");
if (!validate({...receipt.metadata, manifest})) throw Error(JSON.stringify(validate.errors));
console.log(JSON.stringify({scopedPaths: rows.length, validatedRows: Object.keys(manifest).length, cursors: Object.keys(receipt.metadata.cursors).length}));
