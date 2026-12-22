import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { unitKeyV1 } from "../../../🎟️admission/🟦️.ts";
import { componentBatchesV1, unitGraphHistoryKeyV1 } from "../../🟦️.ts";
import { retainedBatchBytesV1, storageGateV1, type RetainedAttemptV1 } from "../🟦️.ts";

const MiB = 1024 ** 2;
const text = readFileSync(new URL("./🧫️fixtures/planner-broker-key.json", import.meta.url), "utf8");
const fixture = JSON.parse(text.replaceAll("path+file:///w", "path+" + pathToFileURL(resolve("/w")).href).replaceAll('"/w/', JSON.stringify(resolve("/w") + "/").slice(0, -1)));
const keys: string[] = fixture.units.map((row: any) => unitKeyV1(row.request, fixture.profile));

test("the planner names every compiled unit as the broker records it, and Python derives the same keys", () => {
  expect(fixture.graph.units.map((unit: any) => unitGraphHistoryKeyV1(unit, fixture.profile))).toEqual(keys);
  const oracle = spawnSync(testPythonV1() ?? "python3", ["-I", "-c", String.raw`import json,sys
data=json.load(sys.stdin)
def key(unit):
    location,fragment=unit["pkg_id"].split("#")
    name,_,version=fragment.rpartition("@")
    name=name or location.rsplit("/",1)[-1]
    crate=unit["target"]["name"].replace("-","_")
    owner=name+"#"+version if crate=="build_script_build" else name
    return "|".join([owner+"@"+crate,unit["platform"] or "host",data["profile"]+"+cgu-"+str(unit["profile"]["codegen_units"]),",".join(sorted(unit["target"]["crate_types"]))])
print(json.dumps([key(unit) for unit in data["graph"]["units"]]))`], { input: JSON.stringify(fixture), encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(keys);
});

test("a retry is charged only for what its lane does not hold, and a pass that lacks room is still refused", () => {
  const history = new Map(fixture.units.map((row: any, index: number) => [keys[index]!, [{ outputBytes: row.outputMiB * MiB }]]));
  const [batch] = componentBatchesV1(fixture.pass, fixture.graph, history as never, 1024 ** 4, fixture.footprints, undefined, fixture.profile);
  expect({ bytes: batch!.bytes, measured: batch!.measured }).toEqual({ bytes: 3313 * MiB, measured: true });
  const context = { lane: "/lane", source: "snapshot", toolchain: "toolchain" };
  const attempt: RetainedAttemptV1 = { ...context, units: fixture.units.map((row: any, index: number) => ({ key: keys[index]!, files: [{ path: row.request.crate, size: row.outputMiB * MiB, modifiedNs: "1" }] })) };
  for (const row of fixture.cases) {
    const net = retainedBatchBytesV1(batch!, context, attempt, (path) => row.present.includes(path) ? { size: fixture.units.find((unit: any) => unit.request.crate === path).outputMiB * MiB, modifiedNs: "1" } : undefined);
    const gate = storageGateV1({ headroomBytes: fixture.headroomMiB * MiB, reserveBytes: fixture.reserveMiB * MiB, predictedBytes: net.bytes, running: [] });
    expect({ neededMiB: gate.neededBytes / MiB, admitted: gate.admitted }, row.name).toEqual({ neededMiB: row.neededMiB, admitted: row.admitted });
  }
});
