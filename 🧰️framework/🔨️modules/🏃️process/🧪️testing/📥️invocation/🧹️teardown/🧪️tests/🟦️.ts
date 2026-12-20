import { afterAll, describe, expect, test } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import corpus from "./🔣️.json" with { type: "json" };
import { createIsolatedTestScratchV1, isolatedScratchSentinelV1, isolatedTeardownFindingV1, retireIsolatedTestImagesV1, withSecondaryFindingV1, type IsolatedImagePortsV1 } from "../🟦️.ts";

const darwin = process.platform === "darwin", parents: string[] = [];
const oracle = (): string => spawnSync("hdiutil", ["info"], { encoding: "utf8" }).stdout ?? "";
const attachedBelow = (root: string): readonly string[] => oracle().split("\n").filter(line => line.startsWith("image-path") && line.includes(root)).map(line => line.split(":").slice(1).join(":").trim());
const fresh = (): string => { const parent = realpathSync(mkdtempSync(join(tmpdir(), "semio-teardown-"))); parents.push(parent); return parent; };

afterAll(() => {
  for (const parent of parents) {
    const left = attachedBelow(parent);
    for (const image of left) spawnSync("hdiutil", ["detach", "-force", join(parent, "m")]);
    rmSync(parent, { recursive: true, force: true });
    expect(left).toEqual([]);
  }
});

describe("isolated image teardown vectors", () => {
  for (const row of corpus.teardowns) test(row.name, () => {
    const finding = isolatedTeardownFindingV1({ root: (row as { root?: string }).root ?? "/r", detached: [], survivors: row.survivors, failures: row.failures });
    expect(finding ?? null).toBe(row.finding);
  });

  test("a secondary finding never replaces the primary error", () => {
    const primary = Error("expected rejection"), kept = withSecondaryFindingV1(primary, "teardown boom");
    expect(kept).toBe(primary);
    expect(primary.message.startsWith("expected rejection\n")).toBe(true);
    expect(primary.message).toContain("Secondary finding");
    expect(primary.message).toContain("Sekundärer Befund");
  });

  test("a faulty roster and a refused detach are reported, not thrown", () => {
    const rows = [{ image: "/r/i/fixed.dmg", mounts: ["/r/i/m"], devices: ["/dev/disk99"] }];
    const refused: IsolatedImagePortsV1 = { list: () => rows, detach: () => ({ detached: false, message: "busy" }) };
    const result = retireIsolatedTestImagesV1("/r", refused);
    expect(result.survivors).toEqual(["/r/i/fixed.dmg"]);
    expect(result.failures[0]).toContain("busy");
    const throwing: IsolatedImagePortsV1 = { list: () => { throw Error("roster down"); }, detach: () => ({ detached: true }) };
    expect(retireIsolatedTestImagesV1("/r", throwing).failures.join()).toContain("roster down");
  });

  test("the sentinel names a survivor and stays quiet when clean", () => {
    const rows = [{ image: "/s/i/fixed.dmg", mounts: ["/s/i/m"], devices: [] }];
    expect(isolatedScratchSentinelV1({ list: () => rows, detach: () => ({ detached: false }) }, ["/s"])).toContain("/s/i/fixed.dmg");
    expect(isolatedScratchSentinelV1({ list: () => [], detach: () => ({ detached: true }) }, ["/s"])).toBeUndefined();
  });
});

describe.skipIf(!darwin)("real hdiutil teardown", () => {
  test("a poisoned, held, stale-path image is force-detached and removed after the test settled", async () => {
    const scratch = createIsolatedTestScratchV1({ SEMIO_TEST_ARTIFACT_DIR: fresh() }), image = join(scratch, "i", "fixed.dmg"), mount = join(scratch, "i", "m");
    mkdirSync(join(scratch, "i"), { recursive: true });
    expect(spawnSync("hdiutil", ["create", "-size", "8m", "-fs", "APFS", "-volname", "teardown", "-quiet", image]).status).toBe(0);
    expect(spawnSync("hdiutil", ["attach", "-nobrowse", "-quiet", "-mountpoint", mount, image]).status).toBe(0);
    writeFileSync(join(mount, "poison"), "held");
    const holder = spawn("sleep", ["600"], { cwd: mount, stdio: "ignore" });
    try {
      rmSync(image);
      expect(attachedBelow(scratch).length).toBe(1);
      expect(() => rmSync(join(scratch, "i"), { recursive: true })).toThrow();
      const teardown = retireIsolatedTestImagesV1(scratch);
      expect(teardown.survivors).toEqual([]);
      expect(teardown.failures).toEqual([]);
      expect(teardown.detached.length).toBe(1);
      expect(attachedBelow(scratch)).toEqual([]);
      expect(existsSync(scratch)).toBe(false);
      expect(isolatedTeardownFindingV1(teardown)).toBeUndefined();
    } finally {
      holder.kill("SIGKILL");
      spawnSync("hdiutil", ["detach", "-force", mount]);
    }
  }, 120000);

  test("sentinel: no image below any test parent of this file survives", () => {
    for (const parent of parents) expect(attachedBelow(parent)).toEqual([]);
  });
});
