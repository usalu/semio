// 🛤️ Validates the motion-paths fixture against its schema with ajv. Usage (repo root): node <this file>
const fs = require("node:fs");
const Ajv = require(require.resolve("ajv", { paths: [process.cwd()] }));
const kit = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🛤️motion-paths";
const read = (path) => JSON.parse(fs.readFileSync(`${kit}/${path}`, "utf8"));
const validate = new (Ajv.default ?? Ajv)({ allErrors: true }).compile(read("🧬️schema/🔣️.json"));
const { paths } = read("🧪️tests/🧫️fixtures/🔣️.json");
const broken = { tracks: [{ ...paths.tracks[0], extent: [320] }] };
const results = [validate(paths), !validate(broken)];
console.log(results.every(Boolean) ? "ok 2/2" : `failed ${JSON.stringify(results)} ${JSON.stringify(validate.errors)}`);
process.exitCode = results.every(Boolean) ? 0 : 1;
