import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { spawnSync } from "node:child_process";
import { summarizeRasterResidency } from "./native-raster-residency.mjs";

const fixture = JSON.parse(readFileSync(new URL("./native-raster-residency-fixture.json", import.meta.url), "utf8"));

test("only complete committed and pruned observations establish GPU residency", () => {
  const oracle = String.raw`import json,sys
value=json.load(sys.stdin)
known={}
for line in value["lines"]:
  if "[TRACE] renderer raster-residency " not in line: continue
  fields=dict(piece.split("=",1) for piece in line.split()[3:])
  identity=(fields["scene"],fields["preview"],fields["operation"])
  stage=fields["stage"]
  group=known.setdefault(identity,{}).setdefault(stage,{"keys":set(),"count":-1})
  if "key" in fields: group["keys"].add(fields["key"])
  else: group["count"]=int(fields["count"])
done=[]
for (scene,preview,operation),stages in known.items():
  if not {"committed","pruned"}<=stages.keys():continue
  if any(len(s["keys"])!=s["count"] for s in stages.values()):continue
  a,b=(stages[s]["keys"] for s in ("committed","pruned"))
  if not b<=a:continue
  done.append(dict(scene=scene,preview=preview,operation=operation,retained=sorted(b),retired=sorted(a-b)))
print(json.dumps(done))`;
  const result = spawnSync("repo", ["tools", "exec", "--light", "python", "--", "-c", oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout.split("\n").find((line) => line.startsWith("["))), fixture.expected);
  assert.deepEqual(summarizeRasterResidency(fixture.lines), fixture.expected);
});
