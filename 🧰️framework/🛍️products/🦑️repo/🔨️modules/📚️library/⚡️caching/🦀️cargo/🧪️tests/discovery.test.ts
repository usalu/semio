import { expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { componentWorkspacesV1 } from "../🟦️.ts";

test("component discovery identifies malformed Cargo manifests and retains the parser cause", () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "cargo-discovery-"));
  try {
    const policy = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching");
    mkdirSync(policy, { recursive: true });
    writeFileSync(join(policy, "🔣️policy.json"), JSON.stringify({ generatedDirectories: [] }));
    const dir = join(root, "sample");
    mkdirSync(dir);
    const manifest = join(dir, "Cargo.toml");
    writeFileSync(manifest, "[package]\nname = \"one\"\nname = \"two\"\n");
    let failure: unknown;
    try { componentWorkspacesV1(root); } catch (error) { failure = error; }
    expect(failure).toBeInstanceOf(Error);
    expect((failure as Error).message).toContain(manifest);
    expect((failure as Error).cause).toBeInstanceOf(Error);
    expect((failure as Error).message).toContain(((failure as Error).cause as Error).message);
    const { name, texts } = failure as Error & { texts: Record<"en" | "de", string> };
    expect(name).toBe("CargoManifestRefused");
    for (const text of [texts.en, texts.de]) { expect(text).toContain(manifest); expect(text).toContain(((failure as Error).cause as Error).message); }
    expect(texts.de).toContain("Cargo-Manifest nicht lesbar");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
