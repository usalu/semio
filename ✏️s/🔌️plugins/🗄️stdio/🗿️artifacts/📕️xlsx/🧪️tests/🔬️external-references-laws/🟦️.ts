import {expect, test} from "bun:test";
import {readdirSync, readFileSync, statSync} from "node:fs";
import {join} from "node:path";

const root = join(import.meta.dir, "..", "..");
const definition = JSON.parse(readFileSync(join(root, "📜️artifact-definition.json"), "utf8"));
const fetchers = /\b(TcpStream|UdpSocket|reqwest|ureq|hyper::|curl::|std::net::)/;

function* runtimeSources(dir: string): Generator<string> {
  for (const name of readdirSync(dir)) {
    if (name === "target" || name === "node_modules" || name.includes("🧪") || name.includes("🔮")) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* runtimeSources(path);
    else if (name.endsWith(".rs")) yield path;
  }
}

test("external references stay a policy-only resource that denies unless explicit", () => {
  const resources = definition.resources.filter((resource: {id: string}) => resource.id === "s.stdio.xlsx.resource.external-references");
  expect(resources).toHaveLength(1);
  expect(resources[0].external_reference_policy).toBe("deny-unless-explicit");
  expect(resources[0].status).toBe("unimplemented");
});

test("the xlsx crates never dereference an external target at runtime", () => {
  const offenders = [...runtimeSources(root)].filter((path) => fetchers.test(readFileSync(path, "utf8")));
  expect(offenders).toEqual([]);
});

test("the relationship mutation records an external target as data only", () => {
  const mutations = definition.mutations.map((mutation: {id: string}) => mutation.id);
  expect(mutations).toContain("s.stdio.xlsx.mutation.set-relationship.v1");
});
