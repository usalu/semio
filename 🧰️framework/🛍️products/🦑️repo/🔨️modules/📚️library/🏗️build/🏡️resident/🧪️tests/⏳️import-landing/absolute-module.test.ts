import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createSlicePoolV1 } from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import { HOST_POLICY_V1, renderBothV1 } from "../../📨️protocol/🎚️policy/🟨️.mjs";
import rows from "./absolute-module.json" with { type: "json" };

test.each(rows)("$name", async row => {
  using db = new Database(":memory:");
  expect(db.query(`
    SELECT ?1='live' wait, CASE WHEN ?1='live' AND ?2<>'land' THEN 1 ELSE 2 END starts,
           CASE WHEN ?1<>'live' OR ?2='land' THEN 'done' WHEN ?2='cancel' THEN 'aborted' ELSE 'slice-import-missing' END outcome
  `).get(row.scope, row.arrival)).toEqual({ wait: +row.wait, starts: row.starts, outcome: row.outcome });

  const base = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "module-wait-"));
  const root = join(base, "live"), frozen = join(base, "frozen"), external = join(base, "external");
  const relative = join("🎛️commands", "🛠️dev"), directory = join(root, relative), name = "mcp-catalog-stage.ts";
  for (const path of [directory, join(external, relative), join(frozen, relative), join(root, "node_modules")]) mkdirSync(path, { recursive: true });
  const absolute = join(directory, name);
  if (row.scope === "escape") symlinkSync(join(external, relative), join(root, "escape"), process.platform === "win32" ? "junction" : "dir");
  const target = { live: absolute, frozen: join(frozen, relative, name), external: join(external, relative, name),
    package: "some-package", escape: join(root, "escape", name), dependency: join(root, "node_modules", name) }[row.scope as "live"];
  const controller = new AbortController(), progress: Array<{ key: string; cause: string; used: number; budget: number; limit: number }> = [];
  let starts = 0, released = 0;
  const pool = createSlicePoolV1({
    workerUrl: new URL("file:///unused.mjs"), maximum: 1, graceMilliseconds: 50, heartbeatMilliseconds: 10,
    restartPolicy: { backoffMilliseconds: [1], settleMilliseconds: 1500, progressMilliseconds: 1000, totalMaximum: 10, sameCauseMaximum: 3 },
    quietPolicy: { milliseconds: 220, maximumMilliseconds: 1500, totalMaximumMilliseconds: 1500, floorMilliseconds: 1 },
    hostMegabytes: 16384, elasticity: HOST_POLICY_V1.sliceHostElasticity, unlearnedMegabytes: 2048,
    reserve: async ({ megabytes }: { megabytes: number }) => ({ megabytes, attach: () => undefined, release: () => { released++; } }),
    awaitCalm: async () => 0,
    createWorker: () => {
      const first = ++starts === 1, listeners: Record<string, (value: unknown) => void> = {};
      queueMicrotask(() => first ? listeners.exit?.(75) : listeners.message?.({ type: "done", graph: {} }));
      return {
        stderrTail: () => first ? `Cannot find module '${target}'` : "",
        on: (event: string, listener: (value: unknown) => void) => { listeners[event] = listener; },
        terminate: async () => 0,
      };
    },
  });
  try {
    const outcome = await pool.run({
      root, ...(row.snapshot ? { snapshot: { digest: "sha256:" + "0".repeat(64), root: frozen } } : {}),
    }, {
      signal: controller.signal,
      onProgress: (_ms: number, detail: any) => {
        if (detail?.decision?.key !== "module-waiting") return;
        progress.push(detail.decision);
        if (progress.length !== 1) return;
        expect(starts).toBe(1);
        expect(released).toBe(1);
        if (row.arrival === "land") writeFileSync(absolute, "export {};\n");
        if (row.arrival === "suffix") writeFileSync(absolute + ".ts", "export {};\n");
        if (row.arrival === "cancel") controller.abort(new Error("cancelled fixture"));
        if (row.arrival === "replace-parent") {
          renameSync(directory, join(root, "retired"));
          symlinkSync(join(external, relative), directory, process.platform === "win32" ? "junction" : "dir");
          writeFileSync(join(external, relative, name), "export {};\n");
        }
      },
    }).then(() => ({ code: "done" }), (error: any) => ({ code: controller.signal.aborted ? "aborted" : error.code, error }));
    expect({ outcome: outcome.code, starts, wait: progress.length > 0 }).toEqual({ outcome: row.outcome, starts: row.starts, wait: row.wait });
    if (row.wait) {
      const decision = progress[0]!;
      const shown = relative.replaceAll("\\", "/") + "/" + name;
      expect(decision.cause).toBe(shown);
      const messages = renderBothV1("host-slice-owners-module-waiting", { ...decision, seconds: 1 });
      for (const text of Object.values(messages)) {
        expect(text).toContain(shown);
        expect(text).not.toContain(root);
        expect(text).not.toMatch(/\{[a-z]+\}/u);
      }
    }
    if ("error" in outcome && row.outcome === "slice-import-missing") {
      expect(outcome.error.key).toBe("host-slice-module-missing");
      expect(outcome.error.fields).toEqual({ missing: relative.replaceAll("\\", "/") + "/" + name, waited: expect.any(Number) });
      expect(outcome.error.message).toContain(name);
    }
  } finally {
    await pool.close();
    rmSync(base, { recursive: true, force: true });
  }
});
