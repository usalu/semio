import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import cases from "./custody.json";

const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const start = source.indexOf("export class FontsScript");
const end = source.indexOf("\n/**", start);
const script = new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(start, end).replace("export class", "class"));

for (const row of cases) {
  test(`font publication custody: ${row.case}`, async () => {
    const db = new Database(":memory:");
    db.exec("create table events (sequence integer primary key, stage text not null)");
    try {
      const note = (stage: string) => db.run("insert into events (stage) values (?)", [stage]);
      const workspace = resolve("fixture-workspace");
      const phase = {}, storage = {}, invocation = { capabilities: {} };
      const store = { root: join(workspace, "products"), control: phase, storage };
      class BundleScript { repoRoot = workspace; invocation = invocation; }
      const ports = {
        BundleScript, join, relative, resolve,
        ROOT: join(workspace, "infinite"),
        FONT_TOOL: "pack-typst-font-assets",
        FONT_ASSET: "fonts.bin",
        fontProtocol: { owner: "fonts", maximumAssetBytes: 16, maximumElapsedMilliseconds: 10 },
        process: { env: {}, platform: process.platform },
        readNativeCallerAuthorityV1: () => ({ original: { buildMode: "release" }, transport: { maximumBytes: 10, maximumLines: 10 } }),
        scriptCompilerAdmissionControlV1: () => phase,
        repositoryLeaseDirectoryV1: () => join(workspace, "leases"),
        scriptInvocationEnvironment: () => ({}),
        acquireCompilerCapacityLeaseV1: async () => ({ release: () => note("release") }),
        withStaticProducerDispatchV1: async (_issued: unknown, _phase: unknown, _published: unknown, run: Function) => run(phase),
        withRepositoryCacheStoreV1: async (_workspace: unknown, partition: string, _issued: unknown, _phase: unknown, run: Function) => {
          expect(partition).toBe("products");
          note(partition);
          return run(store, phase);
        },
        withArtifactScratchV1: async (options: { storage: unknown; phaseControl: unknown }, run: Function) => {
          expect(options.storage).toBe(storage);
          expect(options.phaseControl).toBe(phase);
          note("scratch");
          return run({});
        },
        withArtifactDestinationTaskV1: async (_destination: unknown, _issued: unknown, run: Function) => run({ directory: join(store.root, "scratch"), control: phase, environment: {} }),
        withRepositoryPublishedCargoExecutableV1: async (_manifest: string, _name: string, _workspace: string, _mode: string, _issued: unknown, _phase: unknown, run: Function) => run({ path: "packer", environment: {} }, phase),
        requestedCompilerAdmissionControlV1: () => phase,
        captureOwnedCommandResultV1: async () => {
          note("tool");
          return { status: row.toolStatus, signal: null, stderr: "" };
        },
        lstat: async () => ({ isFile: () => true, isSymbolicLink: () => false, nlink: 1, size: 1 }),
        readFile: async () => new Uint8Array([0]),
        validateFontAsset: () => {
          note("validate");
          if (!row.validAsset) throw Error("invalid font");
        },
        fontAssetPublicationRootV1: (root: string) => join(root, "fonts"),
        withRepositoryArtifactDestinationV1: async (options: { storage: unknown; directory: string }, run: Function) => {
          expect(options.storage).toBe(storage);
          expect(options.directory).toBe(join(store.root, "fonts"));
          return run({});
        },
        stageRepositoryArtifacts: async () => { note("publish"); },
      };
      const Script = new Function(...Object.keys(ports), `${script}\nreturn FontsScript;`)(...Object.values(ports));
      const result = new Script().run([]);
      if (row.error === undefined) await result;
      else await expect(result).rejects.toThrow(row.error);
      expect(db.query<{ stage: string }, []>("select stage from events order by sequence").all().map(({ stage }) => stage)).toEqual(row.events);
    } finally {
      db.close();
    }
  });
}
