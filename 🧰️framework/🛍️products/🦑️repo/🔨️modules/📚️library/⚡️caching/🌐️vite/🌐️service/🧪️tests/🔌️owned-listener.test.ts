import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";

test("the Vite command uses the selected owned port and never borrows its occupant", async () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const tree = ts.createSourceFile("vite-service.ts", source, ts.ScriptTarget.Latest, true);
  const declaration = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "runViteBunxDev");
  if (!declaration) throw Error("Actual Vite service entry required");
  const entry = declaration.getText(tree).replace(/^export /u, "").replace('import("../🟦️.ts")', "loadVite()");
  const executable = ts.transpileModule(entry + "\nreturn runViteBunxDev;", {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;

  const calls: Readonly<{ host: string; port: number; strictPort: boolean }>[] = [];
  let occupied = false;
  let reused = 0;
  const ports = {
    process: { env: { VITE_PORT: "7777" }, exit: () => { throw Error("Vite process exit"); } },
    requireIssuedResourceControlInvocationV1: () => {},
    readViteRuntimeChannelsV1: (rows: unknown[]) => rows,
    checkScriptInvocation: () => {},
    playPollingEnv: (environment: unknown) => environment,
    isDevPortInUse: () => occupied,
    devServerUrl: (host: string, port: number) => `http://${host}:${port}`,
    canReuseDevPort: () => { reused++; return true; },
    resolve,
    readBuildMode: (value: string) => value,
    loadVite: async () => ({
      serveViteCommandV1: async ({ host, port, strictPort }: { host: string; port: number; strictPort: boolean }) => {
        calls.push({ host, port, strictPort });
      },
    }),
  };
  const serve = new Function(...Object.keys(ports), executable)(...Object.values(ports));
  const invocation = { control: { signal: new AbortController().signal } };
  const options = { fixedPort: true, config: "/config.ts", runtimeChannels: [], env: { SEMIO_BUILD_MODE: "release" } };
  const owned = { ...options, ownedListener: { host: "127.0.0.1", port: 6182 } };

  await serve(invocation, {}, "/", [], owned);
  expect(calls).toEqual([{ host: "127.0.0.1", port: 6182, strictPort: true }]);
  for (const flags of [["--port", "6183"], ["--host", "0.0.0.0"], ["--no-strictPort"]]) {
    await expect(serve(invocation, {}, "/", flags, owned)).rejects.toThrow("Vite options changed the owned listener");
  }
  occupied = true;
  await expect(serve(invocation, {}, "/", [], owned)).rejects.toThrow("Owned Vite listener is already in use");
  expect(reused).toBe(0);
  expect(calls).toHaveLength(1);
  await serve(invocation, {}, "/", [], options);
  expect(reused).toBe(1);
  expect(calls).toHaveLength(1);
});
