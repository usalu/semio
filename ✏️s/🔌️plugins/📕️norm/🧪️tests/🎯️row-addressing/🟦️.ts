/** 🎯️ Row-addressing witness of the Python mutation oracle: a declared selector picks the same row out of a list or an id-keyed collection as plain JavaScript property access, and refuses what it cannot address.
 * @see ../🧫️fixtures/🎯️row-addressing/🔣️.json and ../../🔮️oracles/🏃️execution/🔧️verbs/🐍️.py */
import { describe, expect, test } from "bun:test";
import { runToolV1 } from "@semio-tech/process/tools/run";
import { join } from "node:path";
import fixture from "../🧫️fixtures/🎯️row-addressing/🔣️.json" with { type: "json" };

const probe = `import importlib.util,json,sys,types
sys.modules["semio_repo_test"]=types.SimpleNamespace(Adapter=None,Outcome=None,digest=None)
spec=importlib.util.spec_from_file_location("oracle",sys.argv[1]); spec.loader.exec_module(importlib.util.module_from_spec(spec))
verbs=vars(sys.modules["semio_norm_vocabulary_verbs"]); answers=[]
for case in json.loads(sys.argv[2]):
    try: answers.append({"row":verbs["declared_row"](case["items"],case["selector"],case["arguments"],"probe")})
    except verbs["Refused"] as error: answers.append({"refused":error.code})
print(json.dumps(answers))`;

const root = join(import.meta.dir, "../../../../..");
const result = await runToolV1("python", ["-I", "-B", "-c", probe, join(import.meta.dir, "../../🔮️oracles/🏃️execution/🐍️.py"), JSON.stringify(fixture.cases)], { root, capture: true, check: false, overrides: { PYTHONUTF8: "1" } });
if (result.status !== 0) throw new Error(result.stderr);
const answers = JSON.parse(result.stdout) as unknown[];

describe("oracle row addressing", () => {
  test.each(fixture.cases.map((entry, at) => [entry.name, at] as const))("%s", (_name, at) => {
    const entry = fixture.cases[at]!;
    expect(answers[at]).toEqual("refused" in entry ? { refused: entry.refused } : { row: entry.row });
  });
});
