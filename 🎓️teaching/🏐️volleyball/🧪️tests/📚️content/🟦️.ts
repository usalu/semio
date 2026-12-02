/** 📚️ Content catalogs: the technique, rules and lesson catalogs validate against their schemas in ajv (test-only) and in jsonschema (Python oracle), and the cross-document laws hold. */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const ORACLES = resolve(ROOT, "../🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️oracles");
const CLIPS = ["ready-stance", "walk", "jog", "run", "backpedal", "shuffle-left", "shuffle-right", "crossover-left", "crossover-right", "transition-to-approach", "approach-spike", "block-jump", "swing-block-jump", "underhand-serve", "float-serve", "topspin-serve", "jump-serve", "jump-float-serve", "overhand-set", "bump-set", "back-set", "forearm-pass", "dig", "overhand-pass", "tip", "pokey", "roll-shot", "cut-shot", "sky-ball-serve", "sprawl", "pancake", "celebrate"];

type Json = Record<string, any>;
const load = (path: string): Json => JSON.parse(readFileSync(join(ROOT, path), "utf8"));
const SCHEMAS = { technique: "🧬️schema/🎯️technique/🔣️.json", rules: "🧬️schema/📜️rules/🔣️.json", lesson: "🧬️schema/📚️lesson/🔣️.json" } as const;
const CATALOGS = [
  { name: "techniques", schema: SCHEMAS.technique, file: "🗂️catalog/🎯️techniques/🔣️.json" },
  { name: "rules-indoor", schema: SCHEMAS.rules, file: "🗂️catalog/📜️rules/indoor/🔣️.json" },
  { name: "rules-beach", schema: SCHEMAS.rules, file: "🗂️catalog/📜️rules/beach/🔣️.json" },
  { name: "lessons", schema: SCHEMAS.lesson, file: "🗂️catalog/📚️lessons/🔣️.json" },
];

const machineCache = (): string => (process.platform === "darwin" ? join(homedir(), "Library", "Caches", "semio") : process.platform === "win32" ? join(process.env.LOCALAPPDATA ?? join(homedir(), "AppData", "Local"), "semio", "Cache") : join(process.env.XDG_CACHE_HOME ?? join(homedir(), ".cache"), "semio"));

const texts = (node: unknown, path = "$"): [string, { en: string; de: string }][] => {
  if (Array.isArray(node)) return node.flatMap((v, i) => texts(v, `${path}[${i}]`));
  if (node && typeof node === "object") {
    const keys = Object.keys(node);
    if (keys.length === 2 && keys.includes("en") && keys.includes("de")) return [[path, node as { en: string; de: string }]];
    return Object.entries(node).flatMap(([k, v]) => texts(v, `${path}.${k}`));
  }
  return [];
};
const repeated = (ids: string[]) => ids.filter((id, i) => ids.indexOf(id) !== i);

const ajv = new Ajv({ allErrors: true, strict: true });
const validators = Object.fromEntries(Object.entries(SCHEMAS).map(([k, p]) => [p, ajv.compile(load(p))]));
const docs = Object.fromEntries(CATALOGS.map((c) => [c.name, load(c.file)]));
const rotation = load("🧬️schema/🔄️rotation/🔣️.json").$defs;
const phases = new Set<string>(rotation.Phase.enum);
const roles: Record<string, Set<string>> = { "5-1": new Set(["S", "OPP", "OH1", "OH2", "MB1", "MB2", "L"]), "beach-2": new Set(["P1", "P2"]) };
const rotations: Record<string, Set<number>> = { "5-1": new Set([1, 2, 3, 4, 5, 6]), "beach-2": new Set([1, 2]) };

describe("📚️ content catalogs", () => {
  for (const c of CATALOGS) {
    it(`validates ${c.name} against its schema`, () => {
      const validate = validators[c.schema]!;
      expect(validate(docs[c.name]), JSON.stringify(validate.errors)).toBe(true);
    });
    it(`has English and German in every text of ${c.name}`, () => {
      const all = texts(docs[c.name]);
      expect(all.length).toBeGreaterThan(0);
      for (const [path, t] of all) expect(t.en.trim() !== "" && t.de.trim() !== "", path).toBe(true);
    });
  }

  it("keeps identifiers unique", () => {
    expect(repeated(docs.techniques.techniques.map((t: Json) => t.id))).toEqual([]);
    for (const d of ["rules-indoor", "rules-beach"]) {
      expect(repeated(docs[d].sections.map((s: Json) => s.id))).toEqual([]);
      expect(repeated(docs[d].sections.flatMap((s: Json) => s.rules.map((r: Json) => r.id)))).toEqual([]);
    }
    expect(repeated(docs.lessons.lessons.map((l: Json) => l.id))).toEqual([]);
    for (const l of docs.lessons.lessons) expect(repeated(l.steps.map((s: Json) => s.id))).toEqual([]);
    expect(repeated(docs.lessons.glossary.map((g: Json) => g.id))).toEqual([]);
  });

  it("maps every technique to a staffage clip and literature to a source", () => {
    const sources = new Set(docs.techniques.sources.map((s: Json) => s.id));
    for (const t of docs.techniques.techniques) {
      expect(CLIPS, t.id).toContain(t.clip);
      for (const r of [t.launch.speed, t.launch.angle, t.launch.spin.rate, t.contactHeight, t.timing.offsetMs]) {
        expect(r.min, t.id).toBeLessThanOrEqual(r.max);
        if (r.basis === "literature") expect(r.sources.length, t.id).toBeGreaterThan(0);
        for (const s of r.sources) expect(sources.has(s), t.id).toBe(true);
      }
    }
  });

  it("points every lesson state at an existing system, rotation, phase and role", () => {
    for (const l of docs.lessons.lessons) {
      for (const st of [...l.steps.map((s: Json) => s.state), ...(l.responsibilities ?? []).map((r: Json) => r.state)]) {
        expect(st.system, l.id).toBe(l.system);
        expect(phases.has(st.phase), `${l.id} ${st.phase}`).toBe(true);
        expect(rotations[st.system]!.has(st.rotation), `${l.id} ${st.rotation}`).toBe(true);
        if (st.role) expect(roles[st.system]!.has(st.role), `${l.id} ${st.role}`).toBe(true);
      }
      if (l.kind === "role") expect(l.steps.map((s: Json) => s.state.rotation)).toEqual([1, 2, 3, 4, 5, 6]);
    }
  });

  it("covers all seven roles of the 5-1 and the beach lessons", () => {
    const role = docs.lessons.lessons.filter((l: Json) => l.kind === "role").map((l: Json) => l.role);
    expect(new Set(role)).toEqual(roles["5-1"]);
    expect(docs.lessons.lessons.filter((l: Json) => l.kind === "beach").length).toBeGreaterThanOrEqual(4);
  });

  it("agrees with jsonschema (Python oracle) on validity and counts", () => {
    const environment = { ...process.env, UV_PYTHON_DOWNLOADS: "never", UV_PROJECT_ENVIRONMENT: join(machineCache(), "staffage-oracles", "schema") };
    const out = execFileSync("uv", ["run", "--quiet", "--project", ORACLES, "--locked", "--only-group", "schema", "python", "-I", join(ROOT, "🧪️tests/📚️content/🐍️.py")], { env: environment, encoding: "utf8" });
    const report = JSON.parse(out) as { errors: string[]; counts: Record<string, number> };
    expect(report.errors).toEqual([]);
    expect(report.counts.techniques).toBe(docs.techniques.techniques.length);
    expect(report.counts["rules-indoor"]).toBe(docs["rules-indoor"].sections.flatMap((s: Json) => s.rules).length);
    expect(report.counts["rules-beach"]).toBe(docs["rules-beach"].sections.flatMap((s: Json) => s.rules).length);
    expect(report.counts.lessons).toBe(docs.lessons.lessons.length);
    expect(report.counts.glossary).toBe(docs.lessons.glossary.length);
  });
});
