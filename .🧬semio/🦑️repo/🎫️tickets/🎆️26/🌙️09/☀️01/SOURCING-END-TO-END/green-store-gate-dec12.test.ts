import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { storeGateV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import { GREEN_GENERATION_POLICY_V1, greenPublishV1, greenReceiptsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import { fleetFetchContextV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import { adoptGreenRepoReleaseV1, publishGreenRepoReleaseV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json" with { type: "json" };

test("green receipt reads wait for a store gate verdict", async () => {
  const base = mkdtempSync(join(import.meta.dir, "🗑️generated", "green-gate-"));
  const triple = "aarch64-apple-darwin", hex = (n: number) => n.toString(16).padStart(2, "0").repeat(32);
  const receipt = { version: 1, triple, kind: "native-repo", name: "repo-release", sourceClosure: hex(1), identity: "id", toolchain: "tc", generation: hex(2), binary: { name: "repo", sha256: hex(3), bytes: 1 }, release: { name: "r", sha256: hex(4), bytes: 1 }, smoke: { help: true, toolDispatch: true }, contracts: { a: hex(9) }, publishedAtMs: 864000001, publisher: "p" };
  try {
    const directory = join(base, ...GREEN_GENERATION_POLICY_V1.directory, triple);
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, "fixture.json"), JSON.stringify(receipt));
    const { $id: _, ...body } = schema;
    expect(new Ajv({ strict: false }).compile({ ...body, $ref: "#/definitions/Receipt" })(receipt)).toBe(true);
    expect(greenReceiptsV1(base, triple)).toEqual([]);
    expect(await storeGateV1.settle(base)).toBe("ok");
    expect(greenReceiptsV1(base, triple)).toEqual([receipt]);
    const closed = { ...storeGateV1, open: () => false };
    expect(greenReceiptsV1(base, triple, closed)).toEqual([]);
    const newReceipt = { ...receipt, generation: hex(5), binary: { ...receipt.binary, sha256: hex(6) } };
    const healthy = fleetFetchContextV1({}, process.cwd(), { storeRoot: base, remote: undefined });
    expect(await greenPublishV1(healthy, newReceipt, undefined, async () => true)).toEqual({ published: true });
    expect(greenReceiptsV1(base, triple)).toContainEqual(newReceipt);
    const missing = join(base, "missing");
    const context = fleetFetchContextV1({}, process.cwd(), { storeRoot: missing, remote: undefined });
    const outcome = await greenPublishV1(context, receipt, undefined, async () => true);
    expect(outcome).toEqual({ published: false, reason: schema.definitions.Reasons.const.noStore });
    expect(existsSync(missing)).toBe(false);
    const binary = join(base, "missing-output", "repo");
    const adopted = await adoptGreenRepoReleaseV1({ binary, context, home: base, say: () => {} });
    expect(adopted.state).toBe("build");
    const published = await publishGreenRepoReleaseV1({ binary, context, generation: hex(2), say: () => {} });
    expect(published.outcome).toBe("refused");
    expect(existsSync(missing)).toBe(false);
  } finally { rmSync(base, { recursive: true, force: true }); }
});
