import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { basename, dirname, join, relative, resolve } from "node:path";
import { loadProductFunctionsV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./receipt-location.json" with { type: "json" };

test("the release-tool receipt binds its executable to the issued machine workspace", async () => {
  const oracle = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const workspace = resolve(row.workspace);
      const machine = resolve(row.original ?? row.workspace);
      const mode = "release";
      const authority = { original: { buildMode: mode }, repositoryRoot: workspace };
      const invocation = { capabilities: authority };
      const environment = { SEMIO_TASK_TARGET: "release-tool" };
      const name = row.platform === "win32" ? "semio-native-transpile.exe" : "semio-native-transpile";
      const directory = join(machine, ".cache", "b", "p", "m", "browser", mode, "tools", "native-transpile", row.platform);
      const executable = join(directory, name);
      const writes: unknown[] = [];
      const ports = {
        basename, dirname, join,
        process: { env: environment },
        requireIssuedScriptInvocationV1: (input: unknown) => expect(input).toBe(invocation),
        readNativeCallerAuthorityV1: (input: unknown) => {
          expect(input).toBe(invocation.capabilities);
          return authority;
        },
        requireNativeCallerCheckoutV1: (input: unknown, root: string) => {
          expect(input).toBe(authority);
          expect(root).toBe(workspace);
        },
        nativeTranspilePublicationPathV1: (root: string, selectedMode: string, platform: string) => {
          expect([root, selectedMode, platform]).toEqual([workspace, mode, row.platform]);
          return executable;
        },
        artifactReceiptLocationV1: (caller: unknown, root: string, path: string, partition: string) => {
          expect([caller, root, path, partition]).toEqual([authority, workspace, directory, "products"]);
          return { workspace: machine, path };
        },
        recordStoreContentV1: async (record: { workspaceRoot: string }) => {
          expect(relative(record.workspaceRoot, directory).startsWith(".."), row.id).toBe(false);
          writes.push(record);
        },
      };
      const api = await loadProductFunctionsV1(new URL("../📜️script.ts", import.meta.url), ["recordPublishedNativeTranspileV1"], ports);
      const root = oracle.query("select coalesce(?, ?)").values(row.original, row.workspace)[0]![0];
      expect(root).toBe(row.receiptRoot);
      await api.recordPublishedNativeTranspileV1(workspace, invocation, row.platform, environment);
      expect(writes, row.id).toEqual([{ workspaceRoot: resolve(row.receiptRoot), environment, paths: [directory], executablePaths: [executable] }]);
    }
  } finally {
    oracle.close();
  }
});
