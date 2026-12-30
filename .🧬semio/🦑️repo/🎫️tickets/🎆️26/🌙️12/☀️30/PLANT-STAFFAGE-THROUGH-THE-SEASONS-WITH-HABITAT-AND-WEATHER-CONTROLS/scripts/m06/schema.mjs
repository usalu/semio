/** 📐️ The season schema alone, with Ajv and nothing of the engine: `node schema.mjs <season.json>…` prints the first schema errors of every file. A draft must pass here before it is sent to the render server. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const R = "/Users/ueli/Documents/semio";
const require = createRequire(`${R}/package.json`);
const Ajv = require("ajv").default;
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const S = `${R}/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema`;
const ajv = new Ajv({ allErrors: true, strict: false });
ajv.addSchema(read(`${S}/🔣️.json`));
ajv.addSchema(read(`${S}/🎭️style/🔣️.json`));
const validate = ajv.compile(read(`${S}/🍂️season/🔣️.json`));
for (const file of process.argv.slice(2)) console.log(file.split("/").pop(), validate(read(file)) ? "schema ok" : (validate.errors ?? []).slice(0, 12).map((e) => `${e.instancePath} ${e.message} ${JSON.stringify(e.params)}`).join("\n  "));
