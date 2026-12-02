import { writeSync } from "node:fs";
import { pathToFileURL } from "node:url";

const entry = process.argv[2];
process.argv.splice(2, 1);
console.error = (...values) => writeSync(2, `${values.join(" ")}\n`);
await import(pathToFileURL(entry).href);
