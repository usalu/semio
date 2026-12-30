import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const { serviceRefusalTextV1 } = await import(pathToFileURL(resolve(process.argv[2]!)).href);
const cases = JSON.parse(readFileSync(new URL("./service-refusal-0304.json", import.meta.url), "utf8"));
for (const [message, locale, expected] of cases) assert.equal(serviceRefusalTextV1(new Error(message), locale), expected);
assert.equal(serviceRefusalTextV1("installed-service.unavailable", "en"), null);
assert.equal(serviceRefusalTextV1({ message: "inference.capacity" }, "de"), null);
console.log(`${cases.length + 2} service refusal checks passed`);
