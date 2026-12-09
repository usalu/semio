import { describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { actorTypegenPlan, actorTypegenTarget } from "../../🧬️typegen/📋️plan/🟦️.ts";
import { publishActorTypegen } from "../../🧬️typegen/📤️publication/🟦️.ts";
import { actorTypegenContent } from "../../🧬️typegen/🏃️execution/🟦️.ts";
import { renderActorTypegenV1, validateActorSchemaV1, type ActorSchemaTableV1 } from "../../🧬️typegen/🖨️render/🟦️.ts";

const repoRoot = join(import.meta.dir, "../../../../..");
const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
if (!artifacts) throw Error("An original caller artifact directory is required");
mkdirSync(artifacts, { recursive: true });

describe("actor typegen ownership", () => {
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

  test("the mirror is rendered in process from the schema table and equals the published mirror byte for byte", () => {
    const mirror = readFileSync(actorTypegenTarget(repoRoot), "utf8");
    expect(actorTypegenContent().toString("utf8")).toBe(mirror);
    expect(renderActorTypegenV1()).toBe(mirror);
  });

  test("the table validation refuses unversioned, duplicate and mismatched rows", () => {
    const table = (types: ActorSchemaTableV1["types"]): ActorSchemaTableV1 => ({ version: 1, header: "", types });
    expect(() => validateActorSchemaV1(table([{ name: "A", version: 1, typescript: "export type A = 1;" }]))).not.toThrow();
    expect(() => validateActorSchemaV1(table([{ name: "A", version: 0, typescript: "export type A = 1;" }]))).toThrow("positive version");
    expect(() => validateActorSchemaV1(table([{ name: "A", version: 1, typescript: "export type A = 1;" }, { name: "A", version: 1, typescript: "export type A = 2;" }]))).toThrow("duplicate");
    expect(() => validateActorSchemaV1(table([{ name: "A", version: 1, typescript: "export type B = 1;" }]))).toThrow("mismatched");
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

  test("the generated actor root places TypeScript sources in semantic owners", () => {
    const generated = dirname(dirname(actorTypegenTarget(repoRoot)));
    expect(readdirSync(generated, { withFileTypes: true }).filter((entry) => entry.isFile() && entry.name.endsWith(".ts")).map((entry) => entry.name)).toEqual([]);
  });

  test("Nx inputs, native exporter and TypeScript consumers close over the semantic owners", () => {
    const project = JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor/📦️packages/🦀️rust/📋️project.json"), "utf8")) as { namedInputs: { default: (string | object)[] } };
    for (const suffix of ["🧬️typegen/📋️plan/🟦️.ts", "🧬️typegen/📤️publication/🟦️.ts", "🧬️typegen/🏃️execution/🟦️.ts", "🧬️typegen/🖨️render/🟦️.ts", "🧬️typegen/🧬️schema/🔣️.json", "🧪️tests/🧬️typegen/🟦️.ts"]) expect(project.namedInputs.default.some((path) => typeof path === "string" && path.endsWith(suffix))).toBe(true);
    const nativeExporter = readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor/🧪️tests/🧬️typegen/🦀️.rs"), "utf8");
    expect(nativeExporter).toContain("🧬️typegen/🧬️schema/🔣️.json");
    expect(nativeExporter).toContain("include_str!(\"../../🤖️generated/🎭️actor/🟦️.ts\")");
    for (const consumer of ["📬️mailbox/🟦️.ts", "📮️shard-client/📜️wire/🟦️.ts"]) expect(readFileSync(join(repoRoot, "🧰️framework/🔨️modules/🎭️actor", consumer), "utf8")).toContain("../🤖️generated/🎭️actor/🟦️.ts");

  });
});
