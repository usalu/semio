import { expect, test } from "bun:test";
import { javascriptDependencyLaterV1, javascriptDependencyPublicationStepsV1, pacedCustodyCheckV1 } from "../🟦️.ts";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { mcpProvisioningV1, provisionMcpDependenciesV1 } from "../../../../../🎛️commands/🛠️dev/mcp-dependencies.ts";
import cases from "./🔣️.json" with { type: "json" };

test("publication goes scope by scope, the root first, and ends with the whole selection", () => {
  for (const row of cases.steps) {
    const selection = row.selection as never;
    expect(javascriptDependencyPublicationStepsV1(selection, cases.declared), row.id).toEqual(row.expected.map((owners) => (owners ? { kind: "scopes", owners } : selection)));
  }
});

test("a paced custody check observes cancellation always and custody once per interval", () => {
  const controller = new AbortController(), seen: number[] = [];
  let at = 0;
  const check = pacedCustodyCheckV1(() => seen.push(at), controller.signal, cases.pacing.intervalMilliseconds, () => at);
  for (const call of cases.pacing.calls) { at = call; check(); }
  expect(seen).toEqual(cases.pacing.custodyAt);
  controller.abort(new Error("cancelled"));
  expect(() => check()).toThrow("cancelled");
});

test("the unasked start of an MCP server holds below the floor and says so", async () => {
  const folder = mkdtempSync(join(tmpdir(), "unasked-")), binary = join(folder, "server"), workspace = join(import.meta.dir, "../../../../../../../../../..");
  writeFileSync(binary, "");
  try {
    for (const row of cases.unasked) {
      const mode = await mcpProvisioningV1(folder, {}, () => (row.published ? binary : `${binary}-absent`), async () => row);
      expect(typeof mode === "object" ? "hold" : mode, row.id).toBe(row.expected);
    }
    for (const [language, words] of [["en", "must stay free"], ["de", "müssen frei bleiben"]] as const) {
      const lines: string[] = [];
      await expect(provisionMcpDependenciesV1(workspace, { hold: { freeBytes: 812 * 1048576, floorBytes: 13824 * 1048576 } }, (line) => lines.push(line), new AbortController().signal, { SEMIO_LANGUAGE: language })).rejects.toThrow(words);
      expect(lines.join("\n")).toContain("812");
      expect(lines.join("\n")).toContain("13824");
    }
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("a refusal for room is found anywhere in an error chain", () => {
  for (const row of cases.later) expect(javascriptDependencyLaterV1(row.error) ?? null, row.id).toBe(row.expected);
});

test("a scope refused for room is later: finished scopes stay published, the others are still judged, the whole selection waits", async () => {
  const source = readFileSync(join(import.meta.dir, "../../💾️storage/🟦️.ts"), "utf8"), start = source.indexOf("async function runJavascriptDependencyStoreGenerationsV1("), end = source.indexOf("/** 📌️ Pins the generations a producer", start);
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(start, end).replace('await import("../../../../🏗️build/🚀️bootstrap/🟦️.ts")', "bootstrap")), published: string[] = [];
  const ports = {
    bootstrap: { javascriptDeclaredScopesV1: () => cases.declared },
    javascriptDependencyPublicationStepsV1,
    javascriptDependencyLaterV1,
    reclaimJavascriptDependencyPreservationsUnderPressureV1: async () => {},
    requireJavascriptDependencyStoreFrameV1: () => ({}),
    withJavascriptDependencyBindingsGateReleaseV1: async (_frame: unknown, body: () => Promise<unknown>) => body(),
    refuseJavascriptDependencySourceFenceV1: (error: unknown) => error,
    retireJavascriptDependencyPreservationsInStoreV1: async () => {},
    collectJavascriptDependencyGenerationsV1: async () => {},
    runJavascriptDependencyStoreProducerV1: async (_workspace: unknown, _store: unknown, _control: unknown, step: { owners?: string[] }) => {
      const owner = step.owners?.[0] ?? "all";
      if (owner === "✏️s") throw new Error("later", { cause: { purpose: "dependency-admission-refusal" } });
      published.push(owner);
      return { state: "published" };
    },
  };
  const run = new Function(...Object.keys(ports), `${code}\nreturn runJavascriptDependencyStoreGenerationsV1;`)(...Object.values(ports)) as (...args: unknown[]) => Promise<void>;
  await expect(run("", {}, {}, { kind: "all" })).rejects.toThrow("later");
  expect(published).toEqual([".", "🌎️hub"]);
});
