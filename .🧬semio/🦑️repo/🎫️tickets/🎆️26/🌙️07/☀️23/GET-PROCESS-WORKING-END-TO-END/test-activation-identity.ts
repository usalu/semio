import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import cases from "./activation-component-identity-cases.json";
import { processActivationIdentity } from "./process-activation-identity";

test("Process activation identifies all files in a browser component", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const directory = mkdtempSync(join(generated, "activation-identity-"));
  try {
    for (const [file, contents] of Object.entries(cases.files).reverse()) {
      const path = join(directory, file);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, contents);
    }
    expect(await processActivationIdentity(directory)).toEqual({ pluginId: cases.pluginId, artifactSha256: cases.digest });
    for (const { path, contents, digest } of cases.mutations) {
      const name = join(directory, path);
      writeFileSync(name, contents);
      expect(await processActivationIdentity(directory)).toEqual({ pluginId: cases.pluginId, artifactSha256: digest });
      writeFileSync(name, cases.files[path as keyof typeof cases.files]);
    }
    rmSync(join(directory, "🌉️bridge.js"));
    await expect(processActivationIdentity(directory)).rejects.toThrow("Browser component lacks its declared bridge");
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
