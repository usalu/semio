import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { issueStoreReceiptV1, parseStoreReceiptV1, settleStoreReceiptV1, storeReceiptOutputV1, verifyStoreReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import { nativeTranspilePublicationPathV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/🟦️.ts";
import { recordPublishedNativeTranspileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts";
import fixture from "./native-transpile-receipt.json" with { type: "json" };

test("the release-tool receipt transports the platform binary with its publication manifest", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const workspaceRoot = await mkdtemp(join(generated, "nr-"));
  try {
    const declaration = { workspaceRoot, projectRoot: "compiler", target: fixture.target, outputs: [storeReceiptOutputV1(fixture.target)] };
    const issued = issueStoreReceiptV1(declaration);
    const environment = { ...issued, SEMIO_TASK_PROJECT: fixture.project, SEMIO_TASK_TARGET: fixture.target };
    const expected: string[] = [];
    const executables: string[] = [];
    for (const { platform, name } of fixture.platforms) {
      const expectedSuffix = join("browser", "release", "tools", "native-transpile", platform, name);
      const executable = nativeTranspilePublicationPathV1(workspaceRoot, "release", platform);
      expect(executable.endsWith(expectedSuffix)).toBe(true);
      const publication = dirname(executable);
      await mkdir(publication, { recursive: true });
      await writeFile(executable, fixture.binary, { mode: 0o755 });
      executables.push(relative(workspaceRoot, executable).split("\\").join("/"));
      await writeFile(join(publication, ".semio-artifact.json"), fixture.manifest);
      await recordPublishedNativeTranspileV1(workspaceRoot, "release", platform, environment);
      expected.push(relative(workspaceRoot, publication).split("\\").join("/"));
    }
    await settleStoreReceiptV1(declaration, issued, { succeeded: true, startedAtMs: 0 });
    const receipt = parseStoreReceiptV1(await readFile(join(workspaceRoot, "compiler", ".🧾️store", "release-tool.json"), "utf8"));
    expect(receipt.entries.map(entry => entry.path)).toEqual([...expected].sort());
    expect(receipt.entries.map(entry => entry.files)).toEqual([2, 2, 2]);
    expect(receipt.entries.map(entry => entry.executables)).toEqual(executables.sort().map(path => [path]));
    expect(await verifyStoreReceiptV1(workspaceRoot, receipt, "digest")).toEqual({ state: "valid", findings: [] });
    const executable = nativeTranspilePublicationPathV1(workspaceRoot, "release", fixture.platforms[0]!.platform);
    await writeFile(executable, "changed");
    expect((await verifyStoreReceiptV1(workspaceRoot, receipt, "digest")).state).not.toBe("valid");
  } finally {
    await rm(workspaceRoot, { recursive: true, force: true });
  }
});
