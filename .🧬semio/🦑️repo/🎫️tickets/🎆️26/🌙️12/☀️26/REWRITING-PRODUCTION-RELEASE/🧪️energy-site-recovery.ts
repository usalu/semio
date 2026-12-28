import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { resolve, dirname, join } from "node:path";
import Ajv from "ajv";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
const root = process.cwd();
const read = async (p: string) => JSON.parse(await readFile(resolve(root, p), "utf8"));
const framework = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const { parseDevContribution } = await import(resolve(root, framework, "🧩️contribution/🧬️schema/🟦️.ts"));
const contribution = parseDevContribution(await read("✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🧬️schema/🔣️.json"));
const schema = await read(framework + "/🌐️site/🧬️schema/🔣️.json");
const site = await read(contribution.site);
const ajv = new Ajv({ strict: false });
const valid = ajv.compile(schema);
assert.equal(valid(site), true, ajv.errorsText(valid.errors));
assert.deepEqual(validateJsonSchemaSubset(schema, site), []);
assert.deepEqual(site.editors.map((editor: { variant: string }) => editor.variant), ["energy"]);
assert.deepEqual(site.engines ?? [], []);
for (const asset of new Set<string>([site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)])) {
  const svg = await readFile(join(root, dirname(contribution.site), asset), "utf8");
  assert.match(svg, /<svg[\s>]/);
}
console.log("Energy site passes the contribution parser, repository schema validator, Ajv, identity and SVG checks.");
