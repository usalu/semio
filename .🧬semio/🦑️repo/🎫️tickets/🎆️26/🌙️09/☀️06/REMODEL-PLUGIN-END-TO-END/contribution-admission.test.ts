import { expect, test } from "bun:test";
import { existsSync, lstatSync } from "node:fs";
import { join } from "node:path";
import { contributionSourcesV1, verifyContributionSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🧩️contribution-sources.mjs";
import { runtimeInputAdmissionV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
test("one missing contribution leaf refuses only its own variant", () => {
  const root = process.cwd();
  const rows = ["📋️forms", "🔋️energy"].map(name => contributionSourcesV1(root, `✏️s/🧑‍💻dev/🎭️variants/${name}/🧬️schema/🔣️.json`));
  const admissions = rows.map(row => runtimeInputAdmissionV1([], [], row.sources, path => existsSync(join(root, path))));
  expect(admissions[0].status).toBe("admitted");
  verifyContributionSourcesV1(root, rows[0]);
  expect(rows[0].sources.every(path => lstatSync(join(root, path)).isFile())).toBe(true);
  expect(rows[1].sources).not.toContain(rows[1].contribution.ownerRoot);
  expect(admissions[1]).toMatchObject({ status: "refused", missing: { kind: "source", value: "✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🌐️site/🔣️.json" } });
  expect(rows[1].sources).toContain("✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🌐️site/🔣️.json");
});
test("a missing declared contribution remains a source refusal", () => {
  const row = contributionSourcesV1(process.cwd(), "no-such-owner/🧬️schema/🔣️.json");
  expect(runtimeInputAdmissionV1([], [], row.sources, () => false).status).toBe("refused");
  expect(() => contributionSourcesV1(process.cwd(), "../escape")).toThrow();
});

test("refusal is attached to each selected Energy target with the exact source request", async () => {
  const { wire, refusedPlaygroundTargetsV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs");
  wire({ coordinates: {}, nativeManifests: {}, targetPolicy: { executionTargetV1: (_scope: unknown, target: unknown) => target, withCacheDecision: (target: unknown) => target }, bootstrap: {}, sourceAnalyses: {} });
  const row = contributionSourcesV1(process.cwd(), "✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🧬️schema/🔣️.json");
  const admission = runtimeInputAdmissionV1([], [], row.sources, path => existsSync(join(process.cwd(), path)));
  const request = { component: "energy", appScoped: false, sources: row.sources };
  const targets = refusedPlaygroundTargetsV1({ variant: "energy" }, process.cwd(), request, admission);
  const refusal = targets["build-energy-react-release"];
  expect(refusal.cache).toBe(false); expect(refusal.metadata.semio.runtimeInputAdmission).toEqual(admission);
  expect(JSON.parse(Buffer.from(refusal.options.command.split(" ").at(-1)!, "base64").toString())).toEqual(request);
});
