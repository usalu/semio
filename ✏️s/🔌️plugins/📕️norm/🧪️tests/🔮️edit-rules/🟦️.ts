/** 🔮️ Edit-rule witness of the Python mutation oracle: every norm's adapter names a standard whose taxonomy rows are exactly its aggregate's mutations, at least one edit rule is active for it, and a name that matches nothing is an error. */
import { describe, expect, test } from "bun:test";
import { runToolV1 } from "@semio-tech/process/tools/run";
import { readdirSync, readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const norm = join(import.meta.dir, "../..");
const artifacts = join(norm, "🗿️artifacts");
const subset = "🏅️standards/🔖️1/🪆️subsets/✳️any";
const norms = readdirSync(artifacts).filter((folder) => existsSync(join(artifacts, folder, "🏅️standards"))).map((folder) => {
  const tests = join(artifacts, folder, subset, "🧪️tests");
  const adapter = readFileSync(join(tests, readdirSync(tests).find((name) => name.includes("mutate-"))!, "🐍️.py"), "utf8");
  const mutations = JSON.parse(readFileSync(join(artifacts, folder, subset, "🧬️schema/🧬️mutations/🔣️.json"), "utf8")) as { oneOf: unknown[] };
  return { key: folder.replace(/[^a-z0-9]/g, ""), standards: [...new Set([...adapter.matchAll(/Subset\("([^"]+)"/g)].map((match) => match[1]!))], mutations: mutations.oneOf.length };
});

const probe = `import importlib.util,json,sys,types
sys.modules["semio_repo_test"]=types.SimpleNamespace(Adapter=None,Outcome=None,digest=None)
spec=importlib.util.spec_from_file_location("oracle",sys.argv[1]); oracle=importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
verbs=sys.modules["semio_norm_vocabulary_verbs"]; kinds=[]
oracle.declare_kinds=lambda rows,declare=oracle.declare_kinds:(kinds.append(len(rows)),declare(rows))
result={}
for name in sys.argv[2:]:
    try:
        oracle.declare_edit_rules(types.SimpleNamespace(standard=name)); result[name]={"rows":kinds[-1],"active":len(set(verbs.DECLARED)|set(verbs.SETS))}
    except LookupError as error: result[name]={"error":str(error)}
print(json.dumps(result))`;

const names = [...norms.flatMap((entry) => entry.standards), "DIN18599x", "EN 199"];
const result = await runToolV1("python", ["-I", "-B", "-c", probe, join(norm, "🔮️oracles/🏃️execution/🐍️.py"), ...names], { root: join(norm, "../../.."), capture: true, check: false, overrides: { PYTHONUTF8: "1" } });
if (result.status !== 0) throw new Error(result.stderr);
const answers = JSON.parse(result.stdout) as Record<string, { rows?: number; active?: number; error?: string }>;

describe("oracle edit rules", () => {
  test.each(["DIN18599x", "EN 199"])("the unmatched standard name %s is an error", (name) => {
    expect(answers[name]!.error).toContain("matches no taxonomy row");
  });

  test.each(norms.map((entry) => [entry.key, entry] as const))("%s: the adapter's standard name activates the edit rules of every declared mutation row", (_key, entry) => {
    expect(entry.standards.length).toBe(1);
    const answer = answers[entry.standards[0]!]!;
    expect(answer.error).toBeUndefined();
    expect(answer.rows).toBe(entry.mutations);
    expect(answer.active).toBeGreaterThan(0);
  });
});
