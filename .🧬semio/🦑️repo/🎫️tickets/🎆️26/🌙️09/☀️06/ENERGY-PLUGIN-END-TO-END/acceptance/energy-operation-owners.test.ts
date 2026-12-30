import {expect, test} from "bun:test";
import Ajv from "ajv";
import {join, relative, resolve} from "node:path";
import fixture from "./energy-operation-owners.json";
import {ANY} from "./model.ts";

test("native operation markers match their exact authored and compiler owners", async () => {
  const root = resolve(import.meta.dirname, "../../../../../../../..");
  const mutations = join(ANY, "🧬️schema", "🧬️mutations");
  const domain = relative(root, mutations).split("\\").join("/");
  const sources = [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json",
  ];
  const [taxonomy, authority] = await Promise.all(sources.map(async file =>
    (await Bun.file(join(root, file)).json()).mutationDomainOwners[domain],
  ));
  expect(authority).toEqual(taxonomy);
  for (const {collection, operation, keyword} of fixture) {
    const schema = {type: "object", properties: {[collection]: {
      type: "object", properties: {[operation]: {const: keyword}}, required: [operation],
    }}, required: [collection]};
    const ownsExactPath = new Ajv().compile(schema);
    expect(ownsExactPath(authority)).toBe(true);
    const module = await Bun.file(join(mutations, collection, operation, "🦀️.rs")).text();
    expect(module).toContain(`#[dsl(keyword = "${keyword}")]`);
  }
});
