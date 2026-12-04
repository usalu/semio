import { describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, sep } from "node:path";
import { actorTypegenPlan, actorTypegenTarget } from "../../🧬️typegen/📋️plan/🟦️.ts";
import { publishActorTypegen } from "../../🧬️typegen/📤️publication/🟦️.ts";
import { waitForActorTypegenProcess } from "../../🧬️typegen/🏃️execution/🟦️.ts";

const repoRoot = join(import.meta.dir, "../../../../..");
const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
if (!artifacts) throw Error("An original caller artifact directory is required");
mkdirSync(artifacts, { recursive: true });

describe("actor typegen ownership", () => {
  test("the generator contract tracks the Cargo exporter and owns exactly its publication directory", () => {
    const taxonomy = JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"), "utf8"));
    const contract = taxonomy.generatorContracts["actor-typegen"];
    const manifest = Bun.TOML.parse(readFileSync(join(repoRoot, contract.ownerPath, "Cargo.toml"), "utf8")) as { test: { name: string; path: string }[] };
    const exporter = manifest.test.find(row => row.name === "typegen")!;
    expect(contract.inputPatterns).toContain(join(contract.ownerPath, exporter.path).split(sep).join("/"));
    expect(contract.outputRoots.map((row: { path: string }) => row.path)).toEqual([actorTypegenPlan(repoRoot, Buffer.alloc(0)).nodes[0]!.path]);
  });

  test("the plan describes the generated mirror and exact stale siblings", () => {
    const root = mkdtempSync(join(artifacts, "semio-actor-typegen-plan-"));
    try {
      const target = actorTypegenTarget(root);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(join(dirname(target), "stale.ts"), "stale");
      const plan = actorTypegenPlan(root, Buffer.from("actor"));
      expect(plan.contractId).toBe("actor-typegen");
      expect(plan.nodes.map(({ nodeKind }) => nodeKind)).toEqual(["directory", "file"]);
      expect(plan.staleRemovals).toEqual(["🧰️framework/🔨️modules/🎭️actor/🤖️generated/🎭️actor/stale.ts"]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test("publication writes the exact mirror then prunes only its output siblings", () => {
    const root = mkdtempSync(join(artifacts, "semio-actor-typegen-publish-"));
    try {
      const target = actorTypegenTarget(root);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(join(dirname(target), "stale.ts"), "stale");
      mkdirSync(join(dirname(target), "stale-dir"));
      publishActorTypegen(target, Buffer.from("owned\n"));
      expect(readFileSync(target, "utf8")).toBe("owned\n");
      expect(existsSync(join(dirname(target), "stale.ts"))).toBe(false);
      expect(existsSync(join(dirname(target), "stale-dir"))).toBe(false);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test.skipIf(process.platform==="win32")("publication refuses a linked output root before any write or prune", () => {
    const root = mkdtempSync(join(artifacts, "semio-actor-typegen-link-"));
    try {
      const target = actorTypegenTarget(root);
      const external = join(root, "external");
      mkdirSync(external, { recursive: true });
      writeFileSync(join(external, "keep"), "kept");
      mkdirSync(dirname(dirname(target)), { recursive: true });
      symlinkSync(external, dirname(target), "dir");
      expect(() => publishActorTypegen(target, Buffer.from("owned"))).toThrow("symbolic link");
      expect(readFileSync(join(external, "keep"), "utf8")).toBe("kept");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test("native export waiting enforces cancellation and deadline by killing its child", async () => {
    const pending = () => {
      let killed = false;
      return {
        child: { exited: new Promise<number>(() => {}), kill: () => { killed = true; } },
        killed: () => killed,
      };
    };
    const cancelled = pending();
    await expect(waitForActorTypegenProcess(cancelled.child, { deadlineMs: 1_000, isCancelled: () => true, pollMs: 1 })).rejects.toThrow("cancelled");
    expect(cancelled.killed()).toBe(true);
    const timedOut = pending();
    let now = 0;
    await expect(waitForActorTypegenProcess(timedOut.child, { deadlineMs: 2, now: () => now++, pollMs: 1 })).rejects.toThrow("deadline");
    expect(timedOut.killed()).toBe(true);
  });

  test("the generated actor root places TypeScript sources in semantic owners", () => {
    const generated = dirname(dirname(actorTypegenTarget(repoRoot)));
    expect(readdirSync(generated, { withFileTypes: true }).filter((entry) => entry.isFile() && entry.name.endsWith(".ts")).map((entry) => entry.name)).toEqual([]);
  });

  test("Nx inputs, native exporter and TypeScript consumers close over the semantic owners", () => {
    const project = JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor/📦️packages/🦀️rust/📋️project.json"), "utf8")) as { namedInputs: { default: (string | object)[] } };
    for (const suffix of ["🧬️typegen/📋️plan/🟦️.ts", "🧬️typegen/📤️publication/🟦️.ts", "🧬️typegen/🏃️execution/🟦️.ts", "🧪️tests/🧬️typegen/🟦️.ts"]) expect(project.namedInputs.default.some((path) => typeof path === "string" && path.endsWith(suffix))).toBe(true);
    const nativeExporter = readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor/🧪️tests/🧬️typegen/🦀️.rs"), "utf8");
    expect(nativeExporter).toContain("SEMIO_TYPEGEN_OUT");
    expect(nativeExporter).toContain("include_str!(\"../../🤖️generated/🎭️actor/🟦️.ts\")");
    for (const consumer of ["📬️mailbox/🟦️.ts", "📮️shard-client/📜️wire/🟦️.ts"]) expect(readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor", consumer), "utf8")).toContain("../🤖️generated/🎭️actor/🟦️.ts");

  });
});
