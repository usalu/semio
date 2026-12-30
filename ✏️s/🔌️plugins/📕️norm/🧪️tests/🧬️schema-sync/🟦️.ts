/** 🧬️ Schema-sync witness: for every norm artifact (derived from the artifact folders) and every shared norm crate, the committed JSON schema (source of truth) agrees with its Rust model and its TypeScript, proto and GraphQL twins on field names, order, types, optionality, integer bounds and enum members. The checker is language-agnostic: it reads the five committed files and shares no code with the twins it judges.
 * @see ./🐍️check.py (report) and ./🐍️sync.py (repair: JSON follows the Rust model, the twins follow the JSON); the twin generator `repo ./📜️script.ts schema twins` produces every twin from the JSON Schema */
import { describe, expect, test } from "bun:test";
import { runToolV1 } from "@semio-tech/process/tools/run";
import enumVectors from "../🧫️fixtures/🧬️proto-enums/🔣️.json" with { type: "json" };
import structures from "../🧫️fixtures/🧱️schema-structures/🔣️.json" with { type: "json" };
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { renderTwinReport, runTwins } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";

const checker = join(import.meta.dir, "🐍️check.py");
const run = (args: readonly string[] = []) => runToolV1("python", ["-I", "-B", checker, ...args], {
  root: join(import.meta.dir, "../../../../.."),
  capture: true,
  check: false,
  overrides: { PYTHONUTF8: "1" },
});

const roster = JSON.parse((await run(["--list"])).stdout) as Record<string, number>;
const norms = Object.entries(roster).filter(([key]) => !key.startsWith("shared:"));
const sharedUnits = Object.entries(roster).filter(([key]) => key.startsWith("shared:")).reduce((sum, [, units]) => sum + units, 0);

const structureProbe = `import contextlib,io,json,os,runpy,sys,tempfile
cases=json.load(open(sys.argv[2],encoding="utf-8"))["cases"]; answers={}
for case in cases:
    drift=case["drift"]; answers[case["name"]]=[]
    for drifted in (False,True):
        with tempfile.TemporaryDirectory() as scratch:
            root=os.path.join(scratch,"a","b","c","norm"); report=os.path.join(scratch,"report.json")
            for name,content in case["files"].items():
                text=content if isinstance(content,str) else json.dumps(content,ensure_ascii=False,separators=(",",":"))
                if drifted and name==drift["file"]:
                    assert drift["from"] in text, case["name"]; text=text.replace(drift["from"],drift["to"])
                os.makedirs(os.path.dirname(os.path.join(root,name)),exist_ok=True); open(os.path.join(root,name),"w",encoding="utf-8").write(text)
            with contextlib.redirect_stdout(io.StringIO()): runpy.run_path(sys.argv[1])["main"](["--root",root,"--artifact","probe","--no-shared","--json",report])
            answers[case["name"]].append(json.load(open(report,encoding="utf-8")))
print(json.dumps(answers))`;

const compared = await runToolV1("python", ["-I", "-B", "-c", structureProbe, checker, join(import.meta.dir, "../🧫️fixtures/🧱️schema-structures/🔣️.json")], { root: join(import.meta.dir, "../../../../.."), capture: true, check: false, overrides: { PYTHONUTF8: "1" } });
if (compared.status !== 0) throw new Error(compared.stderr);
const structureRows = JSON.parse(compared.stdout) as Record<string, [Row[], Row[]]>;
type Row = { where: string; category: string; detail: string };

describe("schema sync", () => {
  test.each(structures.cases.map((entry) => [entry.name, entry] as const))("%s agrees by structure and its drift is still reported", (name, entry) => {
    const [agreeing, drifted] = structureRows[name]!;
    expect(agreeing).toEqual([]);
    expect(drifted.length).toBeGreaterThan(0);
    for (const row of drifted) expect([row.category, row.detail]).toEqual([entry.drift.category, entry.drift.detail]);
  });

  test("an unknown artifact name is refused in English and German instead of checking nothing", async () => {
    const result = await run(["--artifact", "en19910"]);
    expect(result.status).toBe(2);
    expect(result.stdout).toBe("");
    expect(result.stderr).toContain("Unknown artifact: en19910.");
    expect(result.stderr).toContain("Unbekanntes Artefakt: en19910.");
    const joined = await run(["--artifact en1990 --no-shared"]);
    expect(joined.status).toBe(2);
    expect(joined.stderr).toContain("Unbekanntes Argument:");
  }, 30000);

  test("the sync fixer refuses to write without a named artifact", async () => {
    const scratch = mkdtempSync(join(tmpdir(), "norm-sync-"));
    mkdirSync(join(scratch, "🗿️artifacts"));
    const result = await runToolV1("python", ["-I", "-B", join(import.meta.dir, "🐍️sync.py"), "--apply"], { root: join(import.meta.dir, "../../../../.."), capture: true, check: false, overrides: { SEMIO_NORM_ROOT: scratch, PYTHONUTF8: "1" } });
    rmSync(scratch, { recursive: true, force: true });
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("needs at least one --artifact");
    expect(result.stderr).toContain("braucht mindestens ein --artifact");
  }, 30000);

  test("protobuf enum prefixes preserve consecutive uppercase word boundaries", async () => {
    const result = await runToolV1("python", ["-I", "-B", "-c", "import json,runpy,sys; module=runpy.run_path(sys.argv[1]); print(json.dumps(module['parse_proto'](sys.argv[2]).enums))", checker, join(import.meta.dir, "../🧫️fixtures/🧬️proto-enums/🛰️.proto")], { root: join(import.meta.dir, "../../../../.."), capture: true, check: false });
    expect(result.status).toBe(0);
    expect(JSON.parse(result.stdout)).toEqual(enumVectors);
  }, 30000);

  test("the sync fixer only writes JSON schemas and never degrades generator-owned twins", async () => {
    const sync = join(import.meta.dir, "🐍️sync.py");
    const code = "import runpy,sys; m=runpy.run_path(sys.argv[1],run_name='sync'); ok=False\ntry: m['write_text']('x.proto','new','old')\nexcept ValueError: ok=True\nprint(ok, m['write_text']('x.json','same','same'), 'phase_b' in m)";
    const guarded = await runToolV1("python", ["-I", "-B", "-c", code, sync], { root: join(import.meta.dir, "../../../../.."), capture: true, check: false });
    expect(guarded.stdout.trim()).toBe("True False False");
    const refused = await runToolV1("python", ["-I", "-B", sync, "--phase", "b"], { root: join(import.meta.dir, "../../../../.."), capture: true, check: false });
    expect(refused.status).not.toBe(0);
  }, 30000);

  const agree = async (selection: readonly string[], units: number) => {
    const result = await run([...selection, "--limit", "40"]);
    expect(result.stdout + result.stderr).toStartWith(`units checked=${units} `);
    expect(result.stdout + result.stderr).toContain("mismatches=0");
    expect(result.status).toBe(0);
  };

  test("the all-norm run covers every norm artifact folder and the shared crates, and each has units to compare", () => {
    const artifacts = join(import.meta.dir, "..", "..", "🗿️artifacts");
    const folders = readdirSync(artifacts).filter((folder) => existsSync(join(artifacts, folder, "🏅️standards"))).map((folder) => folder.replace(/[^a-z0-9]/g, ""));
    expect(norms.map(([norm]) => norm).sort()).toEqual(folders.sort());
    expect(norms.filter(([, units]) => units === 0).map(([norm]) => norm)).toEqual([]);
    expect(sharedUnits).toBeGreaterThan(0);
  });

  test("shared norm crates: every JSON schema, its Rust model and its TypeScript, proto and GraphQL twins agree", () => agree(["--shared-only"], sharedUnits), 120000);

  test.each(norms)("%s: every JSON schema, its Rust model and its TypeScript, proto and GraphQL twins agree", (norm, units) => agree(["--artifact", norm, "--no-shared"], units), 120000);

  test("every committed twin equals what its JSON Schema generates, byte for byte (`repo ./📜️script.ts schema twins check --strict`)", () => {
    const root = join(import.meta.dir, "..", "..", "..", "..", "..");
    const report = runTwins(root, ["check", "--under", "✏️s/🔌️plugins/📕️norm", "--explain"]);
    expect(report.problems, renderTwinReport("check", report)).toEqual([]);
    expect(report.counts.drift, renderTwinReport("check", report)).toBe(0);
    expect(report.counts.style, renderTwinReport("check", report)).toBe(0);
    expect(report.styled, report.styled.slice(0, 40).join("\n")).toEqual([]);
  }, 120000);
});
