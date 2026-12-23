/** 🧪️ Contract of `extension-create`: the written folder is exactly the fixture's files, its manifests parse with a third-party TOML reader and point at crates that exist, and every refusal or cancellation leaves nothing behind.
 * @see ./🧫️fixtures/🔣️.json */
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createFlowExtensionV1, FLOW_EXTENSIONS_DIRECTORY_V1, FlowExtensionRefusalV1, parseFlowExtensionRequestV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const repoRoot = resolve(import.meta.dir, "../../../../../..");
const written = (root: string): Record<string, string> => Object.fromEntries((readdirSync(root, { recursive: true, withFileTypes: true }) as import("node:fs").Dirent[]).filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name)).sort().map((path) => [path.slice(root.length + 1).replaceAll("\\", "/"), readFileSync(path, "utf8")]));

async function inScratch(run: (scratch: string, extensions: string) => Promise<void>): Promise<void> {
  const scratch = mkdtempSync(join(tmpdir(), "flow-extension-"));
  try {
    await run(scratch, join(scratch, FLOW_EXTENSIONS_DIRECTORY_V1));
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

test("one request writes exactly the fixture's files and reports each of them", () =>
  inScratch(async (scratch) => {
    const lines: string[] = [];
    const directory = await createFlowExtensionV1(parseFlowExtensionRequestV1(fixture.arguments), { repoRoot: scratch, report: (line) => lines.push(line) });
    expect(directory).toBe(fixture.directory);
    expect(written(join(scratch, directory))).toEqual(fixture.files);
    expect(readdirSync(join(scratch, FLOW_EXTENSIONS_DIRECTORY_V1))).toEqual([directory.slice(directory.lastIndexOf("/") + 1)]);
    expect(lines.length).toBe(Object.keys(fixture.files).length + 1);
  }));

test("the manifests and the script are read by third-party parsers and name crates that exist", () => {
  const files = fixture.files as Record<string, string>;
  for (const [path, content] of Object.entries(files)) {
    if (path.endsWith(".json")) expect(() => JSON.parse(content), path).not.toThrow();
    if (path.endsWith(".ts")) expect(() => new Bun.Transpiler({ loader: "ts" }).transformSync(content), path).not.toThrow();
    if (!path.endsWith("Cargo.toml")) continue;
    const manifest = Bun.TOML.parse(content) as { dependencies?: Record<string, { path?: string }>; "dev-dependencies"?: Record<string, { path?: string }> };
    for (const [name, dependency] of Object.entries({ ...manifest.dependencies, ...manifest["dev-dependencies"] })) {
      const target = resolve(repoRoot, fixture.directory, dirname(path), dependency.path!);
      const own = target.slice(resolve(repoRoot, fixture.directory).length + 1);
      expect(target.startsWith(resolve(repoRoot, fixture.directory)) ? `${own}/Cargo.toml` in files : existsSync(join(target, "Cargo.toml")), `${path}: ${name}`).toBe(true);
    }
  }
});

test("a refused request says why in both languages and writes nothing", () =>
  inScratch(async (scratch, extensions) => {
    mkdirSync(join(extensions, "🧠️logic"), { recursive: true });
    for (const row of fixture.refusals) {
      for (const language of ["en", "de"] as const) {
        const attempt = async () => createFlowExtensionV1(parseFlowExtensionRequestV1([...row.arguments, "--language", language]), { repoRoot: scratch });
        const refusal = await attempt().then(() => undefined, (error: unknown) => error);
        expect(refusal, row.id).toBeInstanceOf(FlowExtensionRefusalV1);
        expect((refusal as FlowExtensionRefusalV1).message, row.id).toBe(row.message[language]);
      }
      expect(readdirSync(extensions), row.id).toEqual(["🧠️logic"]);
    }
  }));

test("a cancellation leaves nothing behind", () =>
  inScratch(async (scratch, extensions) => {
    const cancel = new AbortController();
    await expect(createFlowExtensionV1(parseFlowExtensionRequestV1(fixture.arguments), { repoRoot: scratch, signal: cancel.signal, report: () => cancel.abort() })).rejects.toThrow("Cancelled");
    expect(readdirSync(extensions)).toEqual([]);
  }));
