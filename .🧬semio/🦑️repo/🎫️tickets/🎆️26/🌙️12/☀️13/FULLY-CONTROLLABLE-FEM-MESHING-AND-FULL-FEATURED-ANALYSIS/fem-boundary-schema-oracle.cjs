const fs = require("node:fs");
const Ajv = require("ajv/dist/2020");
const schema = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const fixture = JSON.parse(fs.readFileSync(process.argv[3], "utf8"));
const valid = new Ajv({strict: false}).compile(schema);
if (!valid(fixture) || valid({...fixture, revision: "stale"}) || valid({...fixture, change: {...fixture.change, boundaryVertex: {}}})) throw Error("boundary schema oracle failed");
console.log("PASS: guarded boundary schema and refusal vectors");
