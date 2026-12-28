import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import TOML from "@iarna/toml";
import fixture from "./ifc-preflight-reference-memo.json" with { type: "json" };

const limits = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits");
const { referenceCheckV1 } = await import(pathToFileURL(join(limits, "🔗️references/🟦️.ts")).href);
const policy = await Bun.file(join(limits, "🔣️.json")).json();

test("preflight reuses crate discovery and retains all source findings", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "preflight-memo-"));
  try {
    const files = {
      ...fixture.manifests,
      "app/lib.rs": `pub fn run() {\n${fixture.appCalls.map(name => `${name}();`).join("\n")}\n}\n`,
      "shared/lib.rs": `pub fn ${fixture.sharedFunction}() {}\n`,
    };
    for (const [file, contents] of Object.entries(files)) {
      const path = join(root, file);
      await mkdir(dirname(path), { recursive: true });
      await writeFile(path, contents);
    }
    for (const parse of [Bun.TOML.parse, TOML.parse]) {
      let sharedReads = 0;
      const result = referenceCheckV1(root, ["app/Cargo.toml"], { toml(source: string) {
        if (source.includes('name = "shared"')) sharedReads++;
        return parse(source);
      } }, { ...policy, references: { ...policy.references, workspaces: ["Cargo.toml"], maximumDependants: 0 } });
      expect(result.findings.filter((finding: { code: string }) => finding.code === "function-undefined").map((finding: { item: string }) => finding.item)).toEqual(fixture.expectedUndefined);
      expect(sharedReads).toBe(fixture.maximumSharedManifestReads);
    }
  } finally {
    await rm(root, { recursive: true });
  }
});
