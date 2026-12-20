import { test, expect } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync, readFileSync, copyFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { packageNativeRelease } from "../🟦️.ts";
import fixture from "./release.json";

test("native archives retain platform executable names and supplied policies", () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-release-"));
  try {
    const binary = join(root, "binary");
    if (process.platform === "darwin") copyFileSync("/usr/bin/true", binary);
    else writeFileSync(binary, "fixture");
    const files = fixture.files.map(name => { const source = join(root, name); writeFileSync(source, name); return { source, name }; });
    expect(() => packageNativeRelease({ binary, name: "example", version: "1", output: root, files: [{ source: binary, name: "nested\\bad" }] })).toThrow();
    for (const row of fixture.cases) {
      const archive = packageNativeRelease({ binary, name: "example", version: "1", output: root, platform: row.platform, arch: "x64", files });
      const listing = spawnSync("tar", ["-tzf", archive], { encoding: "utf8" });
      expect(listing.status).toBe(0);
      expect(listing.stdout.trim().split("\n").filter(name => !name.endsWith("/")).sort()).toEqual([row.executable, ...fixture.files].map(name => `example-1/${name}`).sort());
      for (const name of fixture.files) {
        const extracted = spawnSync("tar", ["-xOzf", archive, `example-1/${name}`], { encoding: "utf8" });
        expect(extracted.status).toBe(0);
        expect(extracted.stdout).toBe(readFileSync(join(root, name), "utf8"));
      }
    }
  } finally { rmSync(root, { recursive: true, force: true }); }
});
