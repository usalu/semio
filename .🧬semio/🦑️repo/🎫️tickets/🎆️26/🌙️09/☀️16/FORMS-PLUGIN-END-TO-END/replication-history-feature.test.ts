/** 🧪 Verifies Cargo feature forwarding for bounded history tests. */
import { expect, test } from "bun:test";
import toml from "@iarna/toml";

const framework = "🧰️framework/🔨️modules/📡️replication";
const spr = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr";
const packageManifest = "📦️packages/🦀️rust/Cargo.toml";

test("SPR forwards the opt-in history limit to the causal implementation", async () => {
  const paths = [spr,framework,`${framework}/🔗️causal`];
  const [protocol,facade,causal] = await Promise.all(paths.map(async path =>
    toml.parse(await Bun.file(`${path}/${packageManifest}`).text()).features as Record<string,string[]> | undefined));
  expect(protocol?.["history-limit"]).toEqual(["semio-framework-replication/history-limit"]);
  expect(facade?.["history-limit"]).toEqual(["semio-framework-replication-causal/history-limit"]);
  expect(causal?.["history-limit"]).toEqual([]);
  expect(facade?.default ?? []).not.toContain("history-limit");
  expect(causal?.default ?? []).not.toContain("history-limit");
  expect(await Bun.file(`${framework}/🔗️causal/🦀️.rs`).text())
    .toMatch(/#\[cfg\(any\(test, feature = "history-limit"\)\)\]\s+pub fn limit_identities/u);
});
