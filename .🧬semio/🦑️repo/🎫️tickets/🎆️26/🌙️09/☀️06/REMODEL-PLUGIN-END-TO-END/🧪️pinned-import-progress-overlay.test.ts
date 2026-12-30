import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { join } from "node:path";
import { importProgressPlugin, sourceOverlay, transform } from "./📜️pinned-import-progress-overlay.mjs";
import { shellRoot, sourceOverlay as openingOverlay } from "./📜️pinned-opening-progress-overlay.mjs";

const copy = join(homedir(), ".rb/pg");
test("exact import transform preserves its owner and is independent of mounted overlay", async () => {
  const sources = await sourceOverlay(copy);
  expect(() => transform(sources.map((source, i) => source.original + (i === 0 ? " " : "")))).toThrow("hash mismatch");
  for (const source of sources) new Bun.Transpiler({ loader: "tsx" }).transformSync(source.code);
  const mounted = await openingOverlay(join(copy, shellRoot));
  expect(sources.some((source) => mounted.some((other) => source.path === other.path))).toBe(false);
  const scope = sources[1].code;
  expect(scope).toContain('task.progress(status.completed, null, { instanceId: archiveInstanceId');
  expect(scope).toContain('if (!abort.signal.aborted) update(');
  expect(scope).toContain('task.finish();');
  expect(sources[3].code).toContain('onClick={() => abort.abort()}');
  expect(sources[3].code).toContain('!replay && progress?.total != null');
});

test("Vite overlay rejects changed input and omitted modules", async () => {
  const sources = await sourceOverlay(copy);
  const plugin = importProgressPlugin(sources);
  const context = { error: (message: string): never => { throw new Error(message); } };
  plugin.buildStart();
  expect(plugin.transform.call(context, "anything", "/unrelated.ts")).toBeNull();
  expect(() => plugin.transform.call(context, sources[0].original + " ", sources[0].path)).toThrow("changed before transform");
  expect(() => plugin.buildEnd.call(context, undefined)).toThrow("matched 0 of 4");
  for (const source of sources) expect(plugin.transform.call(context, source.original, source.path + "?v=1")?.code).toBe(source.code);
  expect(() => plugin.buildEnd.call(context, undefined)).not.toThrow();
});
