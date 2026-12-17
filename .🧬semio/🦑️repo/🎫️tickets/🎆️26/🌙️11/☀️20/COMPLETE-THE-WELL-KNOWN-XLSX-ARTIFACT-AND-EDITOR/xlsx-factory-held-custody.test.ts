import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {join, resolve} from "node:path";
import fixture from "./xlsx-factory-held-custody.json" with {type: "json"};

test("factory stage retains authority and exact member declarations across source inspection", async () => {
  const root = resolve(import.meta.dir, "../../../../../../..");
  const path = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts");
  const source = await Bun.file(path).text();
  const start = source.indexOf("export async function requirePreparedComponentFactoryRostersV1");
  const end = source.indexOf("\n/**", start);
  expect(start).toBeGreaterThan(0);
  const code = new Bun.Transpiler({loader: "ts"}).transformSync(source.slice(start + "export ".length, end));
  const database = new Database(":memory:");
  const choose = database.query("select count(*) as n from json_each(?1) where json_extract(value, '$.manifest') = ?2 and json_extract(value, '$.name') = ?3");
  try {
    for (const sample of fixture) {
      const workspace = root;
      const group = {plugin: "office", owner: {manifest: "owner/Cargo.toml", name: "owner"}, shards: [{manifest: "leaf/Cargo.toml", package: "leaf"}]};
      const member = group.shards[0]!;
      const manifest = join(workspace, member.manifest);
      const packages = sample.hasDeclaration ? [{manifest, name: member.package}] : [{manifest, name: "other"}];
      const row = choose.get(JSON.stringify(packages), manifest, member.package) as {n: number};
      expect(row.n).toBe(Number(sample.hasDeclaration));
      const proof = {}, scope = {workspace}, cut = {sourceRoot: "held-root", sourceDigest: "cut"};
      let observations = 0;
      const ports = {join, scopes: new WeakMap([[proof, scope]]),
        requirePreparedComponentCutV1: () => {if (!sample.held && observations > 1) throw Error("Live prepared component cut required"); return cut;},
        projectPreparedComponentCutPlanV1: () => ({passes: [{packages}]}),
        componentSnapshotFactoryRostersV1: async () => {
          observations++;
          return [{...group, shards: observations > 1 && sample.roster === "changed" ? [{...member, package: "replacement"}] : group.shards}];
        },
        requirePreparedComponentCutDeclarationV1: (_proof: unknown, _invocation: unknown, _control: unknown, path: string, name: string) => {
          expect([path, name]).toEqual([manifest, member.package]);
        },
      };
      const require = new Function(...Object.keys(ports), code + "\nreturn requirePreparedComponentFactoryRostersV1;")(...Object.values(ports));
      const result = require(proof, {}, {}, new Set([group.plugin]));
      if (sample.error) await expect(result).rejects.toThrow(sample.error);
      else expect(await result).toEqual([group]);
    }
  } finally {database.close();}
});
