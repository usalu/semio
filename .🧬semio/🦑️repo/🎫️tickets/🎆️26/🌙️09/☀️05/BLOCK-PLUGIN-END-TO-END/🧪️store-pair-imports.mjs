import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🔣️store-pair-imports.json", "utf8"));
const source = readFileSync(fixture.module, "utf8");
const escaped = fixture.crate.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const declaration = source.match(new RegExp(`use\\s+${escaped}::\\{([^}]+)\\}\\s*;`));
assert.ok(declaration, "pair merge must import its text codec directly");
for (const name of fixture.names) assert.ok(declaration[1].split(",").map(item => item.trim()).includes(name), `${name} is missing`);
