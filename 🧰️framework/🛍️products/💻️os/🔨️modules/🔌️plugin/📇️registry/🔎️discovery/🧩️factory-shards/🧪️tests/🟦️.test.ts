import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { parseFactoryShardRosterV1, readFactoryShardRosterV1, readReleaseFactoryShardRosterV1, verifyFactoryShardManifestsV1 } from "../🟦️.ts";

test("factory shards admit only a closed disjoint canonical roster", () => {
  const validate = new Ajv().compile(schema);
  for (const row of cases) {
    if (row.valid) { expect(validate(row.value), row.name).toBe(true); expect(parseFactoryShardRosterV1(row.value)).toEqual(row.value); }
    else expect(() => parseFactoryShardRosterV1(row.value), row.name).toThrow();
  }
  const manifest = Bun.TOML.parse('[package.metadata.semio]\nfactory-shards = [{ package = "alpha", manifest = "a/Cargo.toml", component = "alpha", apps = ["a"] }]');
  expect(readFactoryShardRosterV1(manifest)).toEqual([{ package: "alpha", manifest: "a/Cargo.toml", component: "alpha", apps: ["a"] }]);
  expect(readFactoryShardRosterV1({ package: {} })).toBeUndefined();
});

test("physical held manifest must declare the selected Cargo package", async () => {
  const manifest = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/🧩️component/📦️packages/🦀️rust/Cargo.toml";
  const rows = [{ package: "semio-hub-stdio-pdf-1-7-editors-component", manifest, component: "fixture", apps: ["a"] }];
  await verifyFactoryShardManifestsV1(process.cwd(), rows, Bun.TOML.parse);
  await expect(verifyFactoryShardManifestsV1(process.cwd(), [{ ...rows[0]!, package: "other" }], Bun.TOML.parse)).rejects.toThrow("Cargo package differs");
});

import codecCases from "./codec-owner.json" with { type: "json" };
import codecSchema from "../🧬️schema/codec-owner.json" with { type: "json" };
import creationCases from "./creation-target.json" with { type: "json" };
import creationSchema from "../🧬️schema/creation-target.json" with { type: "json" };

test("release codec owner is authored and belongs to the exact factory roster", () => {
  const valid = new Ajv().compile(codecSchema);
  for (const row of codecCases.cases) {
    const semio = {
      ...("noRoster" in row ? {} : { "factory-shards": codecCases.rows }),
      ...("owner" in row ? { "factory-codec-owner": row.owner } : {}),
    };
    const manifest = { package: { metadata: { semio } } };
    expect(valid(semio["factory-codec-owner"]) && (semio["factory-shards"]?.some(factory => factory.component === row.owner) ?? false), row.name).toBe(row.valid);
    if (row.valid) expect(readReleaseFactoryShardRosterV1(manifest)).toEqual({ shards: codecCases.rows, codecOwner: row.owner });
    else expect(() => readReleaseFactoryShardRosterV1(manifest), row.name).toThrow();
  }
  expect(readReleaseFactoryShardRosterV1({ package: {} })).toBeUndefined();
});

test("release creation target belongs to one authored editor",()=>{
 const validate=new Ajv().compile(creationSchema);
 for(const row of creationCases.cases){const value=row.value as {app?:string;artifact?:string;schema?:string}|null,app=value?.app,oracle=validate(value)&&typeof app==="string"&&app.endsWith("#editor")&&creationCases.roster.some(shard=>shard.apps.includes(app));expect(oracle,row.name).toBe(row.valid);const manifest={package:{metadata:{semio:{"factory-shards":creationCases.roster,"factory-codec-owner":"editor","factory-creation-target":value}}}};if(row.valid)expect(readReleaseFactoryShardRosterV1(manifest)?.creationTarget).toEqual({appId:app,artifactKind:value?.artifact,artifactSchema:value?.schema});else expect(()=>readReleaseFactoryShardRosterV1(manifest),row.name).toThrow();}
 const base={package:{metadata:{semio:{"factory-shards":creationCases.roster,"factory-codec-owner":"editor"}}}};expect(readReleaseFactoryShardRosterV1(base)?.creationTarget).toBeUndefined();
});

test("PDF release source names its intended 1.7 creation editor",async()=>{
 const path="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml",manifest=Bun.TOML.parse(await Bun.file(path).text());
 expect(readReleaseFactoryShardRosterV1(manifest)?.creationTarget).toEqual({appId:"s.stdio.pdf@1.7/*#editor",artifactKind:"s.stdio.pdf",artifactSchema:"stdio.pdf.1.7"});
});
