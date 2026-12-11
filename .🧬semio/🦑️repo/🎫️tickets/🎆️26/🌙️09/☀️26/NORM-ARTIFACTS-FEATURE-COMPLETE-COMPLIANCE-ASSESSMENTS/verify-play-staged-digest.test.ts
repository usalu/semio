import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { builtPluginModulesRootIn } from "@semio-tech/framework-os-dev/activation";
import { frameworkOsViteArtifactPathsV1 } from "@semio-tech/framework-os-dev/builder/vite/artifacts";
import { repositoryCachePartitionRootDataV1 } from "@semio-tech/repo-lib/storage";
import fixture from "./play-staged-digest.json";
import { mergePlayActivationReceipts, playInstalledArtifactSha256 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/♻️activation/🟦️.ts";

test("the staged Play font and component bytes identify the matching receipt", () => {
  const sink = join(import.meta.dirname, "🗑️generated");
  mkdirSync(sink, { recursive: true });
  const workspace = mkdtempSync(join(sink, "p-"));
  const moduleRoot = builtPluginModulesRootIn(workspace, "prototype");
  const fonts = frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(workspace, "products"), "prototype").fonts;
  const component = join(moduleRoot, fixture.componentDirectory);
  const put = (path: string, value: string) => {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, value);
  };
  const receipt = (name: string, digest: string) => ({
    lane: name,
    receipt: { schema: "semio.dev.activation/v1" as const, variant: name, profile: "prototype" as const, plugins: [{ pluginId: fixture.componentId, artifactSha256: digest, rebuiltAt: 1 }] },
  });
  const lanes = [receipt("old-lane", fixture.cases[0]!.expectedSha256), receipt("new-lane", fixture.cases[1]!.expectedSha256)];
  try {
    for (const [file, value] of Object.entries(fixture.sharedFiles)) put(join(moduleRoot, file), value);
    for (const [file, value] of Object.entries(fixture.componentFiles)) put(join(component, file), value);
    for (const row of fixture.cases) {
      put(join(fonts, fixture.fontName), row.fontContents);
      const installedArtifactSha256 = playInstalledArtifactSha256(workspace);
      expect(installedArtifactSha256(fixture.componentId)).toBe(row.expectedSha256);
      const warnings: string[] = [];
      const merged = mergePlayActivationReceipts(lanes, [fixture.componentId], "standards", { installedArtifactSha256, warn: line => warnings.push(line) });
      expect(merged.plugins[0]?.artifactSha256).toBe(row.expectedSha256);
      expect(warnings).toHaveLength(1);
    }
    rmSync(join(fonts, fixture.fontName));
    const installedArtifactSha256 = playInstalledArtifactSha256(workspace);
    expect(installedArtifactSha256(fixture.componentId)).toBeUndefined();
    expect(() => mergePlayActivationReceipts(lanes, [fixture.componentId], "standards", { installedArtifactSha256 })).toThrow(/unreadable/);
  } finally { rmSync(workspace, { recursive: true, force: true }); }
});
