import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readProtectedNativeMountedCapture, validate } from "./native-mounted-group-gate";
import { nativeMountedRendererTestRequestV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🧊️native/🟦️.ts";
import { readCargoExecutableTestRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧪️testing/📦️executable/🟦️.ts";
import fixture from "./native-mounted-group-evidence.json";
import nativeContract from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🧪️native-hub-group.json" with { type: "json" };
import authoredGroups from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/📋️index/🔣️.json" with { type: "json" };

type Evidence = typeof fixture;

test("the protected Hub route requests a managed renderer library test executable", async () => {
  const request = readCargoExecutableTestRequestV1(nativeMountedRendererTestRequestV1);
  expect(request.package).toBe("semio-renderer-wgpu");
  expect(request.target).toEqual({ kind: "lib", name: "semio_renderer_wgpu" });
  expect(request.arguments).toEqual(["native_hub_group_hot_swap_retains_the_mounted_session", "--ignored", "--nocapture"]);
  expect(await Bun.file(request.manifest).text()).toContain('name = "semio-renderer-wgpu"');
});

const invalidations = [
  (x: Evidence) => { x.groups[1]!.steps[1]!.session = "other"; },
  (x: Evidence) => { x.groups[2]!.steps[2]!.generation = "partial"; },
  (x: Evidence) => { x.groups[3]!.steps[1]!.generation = x.groups[3]!.steps[0]!.generation; },
  (x: Evidence) => { x.groups[4]!.steps[3]!.generation = "still-mounted"; },
  (x: Evidence) => { x.groups[2]!.steps[2]!.offer = "stale"; },
  (x: Evidence) => { x.groups[0]!.steps[1]!.members.pop(); },
  (x: Evidence) => { x.groups[0]!.steps[3]!.retained.pop(); },
  (x: Evidence) => { x.groups[4]!.steps[3]!.members.push("stdio"); },
  (x: Evidence) => { x.groups.pop(); },
  (x: Evidence) => { x.groups[2]!.tag = x.groups[1]!.tag; },
];

test("all retained native groups require exact membership, one session and atomic cancellation", () => {
  expect(() => validate(fixture)).not.toThrow();
  for (const change of invalidations) {
    const input = structuredClone(fixture);
    change(input);
    expect(() => validate(input)).toThrow();
  }
});

test("the protected runner accepts exactly one record for its native process and workspace", () => {
  const scope = { host: fixture.host, space: fixture.space };
  const marker = "native-hub-group-evidence " + JSON.stringify(fixture);
  expect(readProtectedNativeMountedCapture("running one test\r\n" + marker + "\r\n", scope)).toEqual(fixture);
  const harnessLine = "test retained::native_hub_group_hot_swap_retains_the_mounted_session ... " + marker;
  expect(readProtectedNativeMountedCapture("running 1 test\n" + harnessLine + "\nok\n", scope)).toEqual(fixture);
  expect(() => readProtectedNativeMountedCapture(marker + "\n" + harnessLine, scope)).toThrow();
  expect(() => readProtectedNativeMountedCapture("unrelated line " + marker, scope)).toThrow();
  expect(() => readProtectedNativeMountedCapture(JSON.stringify(fixture), scope)).toThrow();
  expect(() => readProtectedNativeMountedCapture(marker + "\n" + marker, scope)).toThrow();
  expect(() => readProtectedNativeMountedCapture("native-hub-group-evidence null", scope)).toThrow();
  const extra = { ...fixture, unexpected: "private process value" };
  expect(readProtectedNativeMountedCapture("native-hub-group-evidence " + JSON.stringify(extra), scope)).toEqual(fixture);
  for (const change of invalidations) {
    const input = structuredClone(fixture);
    change(input);
    expect(() => readProtectedNativeMountedCapture("native-hub-group-evidence " + JSON.stringify(input), scope)).toThrow();
  }
  for (const field of ["host", "space"] as const) {
    expect(() => readProtectedNativeMountedCapture(marker, { ...scope, [field]: "other" })).toThrow();
  }
});

test("the native and browser contracts cover exactly the same published group members", () => {
  using db = new Database(":memory:");
  const authored = db.query(`SELECT key AS tag, value AS members FROM json_each(?1) ORDER BY key`)
    .all(JSON.stringify(authoredGroups)) as { tag: string; members: string }[];
  expect([...nativeContract.groups].sort((a, b) => a.tag.localeCompare(b.tag)))
    .toEqual(authored.map(group => ({ tag: group.tag, members: JSON.parse(group.members) })));
  const retained = nativeContract.groups.find(group => group.tag === nativeContract.retain.tag)!;
  const target = nativeContract.groups.find(group => group.tag === nativeContract.retain.during)!;
  const overlap = db.query(`SELECT value FROM json_each(?1) INTERSECT SELECT value FROM json_each(?2)`);
  expect(overlap.all(JSON.stringify(target.members), JSON.stringify(retained.members))).toEqual([]);
  expect(target.members.length).toBeGreaterThan(1);
  const transitions = db.query(`SELECT json_extract(value, '$.action') AS action,
    json_extract(value, '$.terminal') AS terminal, json_extract(value, '$.mounted') AS mounted
    FROM json_each(?1) ORDER BY CAST(key AS INTEGER)`);
  for (const group of fixture.groups) {
    expect(transitions.all(JSON.stringify(nativeContract.actions)))
      .toEqual(group.steps.map(row => ({ action: row.action, terminal: row.terminal, mounted: Number(row.generation !== null) })));
  }
});
