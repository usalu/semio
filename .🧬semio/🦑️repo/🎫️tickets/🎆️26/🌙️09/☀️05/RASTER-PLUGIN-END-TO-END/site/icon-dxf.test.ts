import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { requirePinnedTestToolV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import { writeIconDxf } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📤️export/📐️dxf/🟦️.ts";
import fixture from "./icon-dxf.json";

function readEntities(text: string) {
  const lines = text.trimEnd().split("\n");
  const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
  const start = groups.findIndex(([code, value]) => code === 2 && value === "ENTITIES") + 1;
  const records: (typeof groups)[] = [];
  for (const pair of groups.slice(start)) {
    if (pair[0] === 0 && pair[1] === "ENDSEC") break;
    if (pair[0] === 0) records.push([]);
    records.at(-1)?.push(pair);
  }
  return records;
}

test("CAD entities preserve sheet scale, layer and quadratic control points", () => {
  const oracle = spawnSync(requirePinnedTestToolV1("python"), ["-c", "import json,re,sys,xml.etree.ElementTree as ET\nr=ET.fromstring(sys.stdin.read()); x,y,w,h=map(float,r.attrib['viewBox'].split()); a=float(r.attrib['width'][:-2]); b=float(r.attrib['height'][:-2]); p=list(map(float,re.findall(r'-?\\d+',r[0][0].attrib['d']))); print(json.dumps([[(u-x)*a/w,(y+h-v)*b/h] for u,v in zip(p[::2],p[1::2])]))"], { input: fixture.svg, encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(fixture.points);
  const bytes = writeIconDxf(fixture.svg);
  const text = new TextDecoder().decode(bytes);
  const records = readEntities(text);
  expect(records.map(row => row[0]![1])).toEqual(fixture.entities);
  expect(records.every(row => row.find(([code]) => code === 8)?.[1] === "visible-lines")).toBe(true);
  expect(text).toContain("$INSUNITS\n70\n4\n");
  const coordinates = (row: typeof groups) => row.filter(([code]) => code >= 10 && code <= 31).map(([, value]) => Number(value));
  expect(coordinates(records[0]!)).toEqual(fixture.points.slice(0, 2).flatMap(([x,y]) => [x,y,0]));
  expect(coordinates(records[1]!)).toEqual(fixture.points.slice(1).flatMap(([x,y]) => [x,y,0]));
  expect(writeIconDxf(fixture.svg)).toEqual(bytes);
});


test("the CAD contour clips at the original SVG ellipse and discards an entirely exterior line", () => {
  const { svg, endpoints } = fixture.ellipse;
  const records = readEntities(new TextDecoder().decode(writeIconDxf(svg)));
  expect(records.map(row => row[0]![1])).toEqual(["LINE"]);
  const coordinates = records[0]!.filter(([code]) => [10, 20, 11, 21].includes(code)).map(([, value]) => Number(value));
  expect(coordinates).toEqual(endpoints.flat());
});
