/** 🔄️ Law: a receipt that differs from the built bytes is re-activated once and never served while it still differs; the digests agree with Python `hashlib`.
 * @see ../🟦️.ts */
import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { requireTestToolV1 } from "@semio-tech/process/testing/toolchain";
import { MODULE_BRIDGE_FILE } from "../../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { nextActivationReceipt } from "../../🟦️.ts";
import { currentActivationReceiptV1, staleActivationComponentsV1 } from "../🟦️.ts";
import fixture from "./stale-receipt.json";

const here = dirname(fileURLToPath(import.meta.url)), roots: string[] = [];
afterAll(() => { for (const root of roots) rmSync(root, { recursive: true, force: true }); });

const oracle = (): Record<"bridge" | "rebuiltBridge", string> => {
  const run = spawnSync(requireTestToolV1("python"), ["-I", join(here, "stale-receipt.py"), FONT_ASSET, MODULE_BRIDGE_FILE], { encoding: "utf8" });
  expect(run.status, run.stderr).toBe(0);
  return JSON.parse(run.stdout);
};

function build() {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-stale-receipt-")), component = fixture.component, font = join(root, "font.bin");
  roots.push(root);
  for (const name of fixture.directories) mkdirSync(join(root, name), { recursive: true });
  for (const [name, text] of Object.entries(fixture.supportFiles)) { mkdirSync(join(root, dirname(name)), { recursive: true }); writeFileSync(join(root, name), text); }
  writeFileSync(font, fixture.font);
  const bridge = (text: string) => { mkdirSync(join(root, component.directoryName), { recursive: true }); writeFileSync(join(root, component.directoryName, MODULE_BRIDGE_FILE), text); };
  bridge(component.bridge);
  const check = (receipt: ReturnType<typeof nextActivationReceipt>) => staleActivationComponentsV1({ moduleRoot: root, fontAsset: font, receipt, directoryName: () => component.directoryName });
  return { bridge, check };
}
const receiptOf = (artifactSha256: string) => nextActivationReceipt("raster", "prototype", [{ pluginId: fixture.component.pluginId, artifactSha256 }]);

describe("stale activation receipt", () => {
  test("matches the independent digest and flags only a changed component", async () => {
    const expected = oracle(), built = build();
    expect(await built.check(receiptOf(expected.bridge))).toEqual([]);
    built.bridge(fixture.component.rebuiltBridge);
    expect(await built.check(receiptOf(expected.bridge))).toEqual([fixture.component.pluginId]);
    expect(await built.check(receiptOf(expected.rebuiltBridge))).toEqual([]);
  });

  test("a current receipt is served without activation", async () => {
    const expected = oracle(), built = build(), receipt = receiptOf(expected.bridge);
    let activations = 0;
    expect(await currentActivationReceiptV1({ read: () => receipt, stale: built.check, activate: async () => { activations++; } })).toBe(receipt);
    expect(activations).toBe(0);
  });

  test("a stale receipt is re-activated once and the refreshed one is served", async () => {
    const expected = oracle(), built = build();
    let published = receiptOf(expected.bridge), activations = 0, reported: readonly string[] = [];
    built.bridge(fixture.component.rebuiltBridge);
    const served = await currentActivationReceiptV1({ read: () => published, stale: built.check, activate: async () => { activations++; published = receiptOf(expected.rebuiltBridge); }, report: ids => { reported = ids; } });
    expect(activations).toBe(1);
    expect(reported).toEqual([fixture.component.pluginId]);
    expect(served).toBe(published);
  });

  test("a receipt that still differs after activation is refused", async () => {
    const expected = oracle(), built = build();
    built.bridge(fixture.component.rebuiltBridge);
    await expect(currentActivationReceiptV1({ read: () => receiptOf(expected.bridge), stale: built.check, activate: async () => {} })).rejects.toThrow(`Activation artifact differs: ${fixture.component.pluginId}`);
  });
});
