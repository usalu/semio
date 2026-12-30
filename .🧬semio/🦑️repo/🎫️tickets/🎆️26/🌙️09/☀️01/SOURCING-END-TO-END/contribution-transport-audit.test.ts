import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { globSync } from "glob";
import { scopeContributionsJson } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🧾️contributions-json/🟦️.ts";
import { ContributionStore, contributionCrossings } from "../../../../../../../🧰️framework/🔨️modules/🧩️contribution-store/🟦️.ts";

test("current sourcing definitions survive authenticated pages", () => {
  const paths = globSync("✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/*/🧩️component/🔣️.json");
  const loaded = paths.map((path) => JSON.parse(require("node:fs").readFileSync(path, "utf8"))).map((descriptor) => ({ pluginId: descriptor.packageId, manifest: descriptor.manifest }));
  const pack = scopeContributionsJson(loaded, "sourcing", ["sourcing.module"]);
  const entries = JSON.parse(pack);
  const definitions = entries.map((entry: any) => entry.topicContribution.payload.definitionJson).filter((value: unknown) => typeof value === "string");
  expect(definitions.length).toBe(9);
  expect(Buffer.byteLength(pack)).toBeGreaterThan(262144);
  const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  const crossings = contributionCrossings(pack, digest);
  const store = new ContributionStore(digest);
  for (const crossing of crossings.slice(0, -1)) expect(store.put(JSON.parse(crossing))).not.toHaveProperty("refused");
  const hashes = JSON.parse(crossings.at(-1)!).map((entry: any) => entry.topicContribution.payload.definitionHash).filter(Boolean);
  expect(hashes.length).toBe(definitions.length);
  for (const definition of definitions) expect(store.get(digest(new TextEncoder().encode(definition)))).toBe(definition);
  console.log(JSON.stringify({ entries: entries.length, bytes: Buffer.byteLength(pack), definitions: definitions.length, pages: crossings.length - 1 }));
});
