import {test,expect} from "bun:test";
import { QuadraticBezierCurve, Vector2 } from "three";
import fixture from "./🔣️.json" with {type:"json"};
import lineweights from "./lineweights.json" with {type:"json"};
import {writeIconDxf, writeIconDxfCooperatively} from "../🟦️.ts";
test("symbol tables own unique valid handles and preserve editable geometry",()=>{
 const lines=new TextDecoder().decode(writeIconDxf(fixture.markup)).trimEnd().split("\n");
 const groups=[] as {code:number;value:string}[];for(let i=0;i<lines.length;i+=2)groups.push({code:Number(lines[i]),value:lines[i+1]!});
 const records=[] as {type:string;groups:typeof groups}[];for(const item of groups){if(item.code===0)records.push({type:item.value,groups:[]});else records.at(-1)?.groups.push(item)}
 const tables=records.filter(row=>row.type==="TABLE"),handles=tables.map(row=>row.groups.find(x=>x.code===5)?.value);
 expect(tables.map(row=>row.groups.find(x=>x.code===2)?.value)).toEqual(fixture.tableNames);
 expect(handles.every(x=>typeof x==="string"&&/^[1-9A-F][0-9A-F]*$/.test(x))).toBe(true);
 const allHandles=groups.filter(x=>x.code===5).map(x=>x.value);expect(new Set(allHandles).size).toBe(allHandles.length);
 for(const row of records.filter(row=>row.type==="LTYPE"||row.type==="LAYER")){const own=row.groups.find(x=>x.code===330)?.value;expect(own).toBe(handles[row.type==="LTYPE"?0:1]);expect(row.groups.find(x=>x.code===5)?.value).toBeDefined()}
 const paths = records.filter(row => row.type === "LWPOLYLINE");
 expect(paths).toHaveLength(1);
 expect(paths[0]!.groups.find(group => group.code === 90)?.value).toBe("2");
 const coordinates = paths[0]!.groups.filter(group => group.code === 10 || group.code === 20).map(group => Number(group.value));
 expect(coordinates).toEqual(fixture.straightPoints.flat());
});


test("DXF keeps the quadratic drawing path as an editable polyline", () => {
  const { points, sheetHeight, sampleCount } = fixture.quadratic;
  const [start, control, end] = points.map(point => point.join(" "));
  const markup = `<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="${sheetHeight}mm" viewBox="0 0 10 ${sheetHeight}"><path d="M ${start} Q ${control} ${end}" fill="none" stroke="black"/></svg>`;
  const lines = new TextDecoder().decode(writeIconDxf(markup)).trimEnd().split("\n");
  const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
  const entity = groups.findIndex(([code, value]) => code === 0 && value === "LWPOLYLINE");
  expect(entity).toBeGreaterThan(-1);
  const endEntity = groups.findIndex(([code], index) => index > entity && code === 0);
  const polyline = groups.slice(entity + 1, endEntity);
  const x = polyline.filter(([code]) => code === 10).map(([, value]) => Number(value));
  const y = polyline.filter(([code]) => code === 20).map(([, value]) => Number(value));
  expect(polyline.find(([code]) => code === 90)?.[1]).toBe(String(sampleCount));
  expect([x.length, y.length]).toEqual([sampleCount, sampleCount]);
  const [a, b, c] = points.map(([u, v]) => new Vector2(u, v));
  const oracle = new QuadraticBezierCurve(a!, b!, c!);
  for (const [index, point] of oracle.getPoints(sampleCount - 1).entries()) {
    expect(x[index]!).toBeCloseTo(point.x, 6);
    expect(y[index]!).toBeCloseTo(sheetHeight - point.y, 6);
  }
});

test("touching subpaths remain separate editable contours", () => {
  const lines = new TextDecoder().decode(writeIconDxf(fixture.touchingSubpaths.markup)).trimEnd().split("\n");
  const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
  const polylines = groups.flatMap(([code, value], index) => {
    if (code !== 0 || value !== "LWPOLYLINE") return [];
    const end = groups.findIndex(([next], at) => at > index && next === 0);
    const coordinates = groups.slice(index + 1, end).filter(([group]) => group === 10 || group === 20).map(([, coordinate]) => Number(coordinate));
    return [Array.from({ length: coordinates.length / 2 }, (_, at) => coordinates.slice(at * 2, at * 2 + 2))];
  });
  expect(polylines).toEqual(fixture.touchingSubpaths.points);
});

test("quadratic approximation stays within a physical tolerance on a large anisotropic sheet", () => {
  const { millimetres, viewBox, points, toleranceMm } = fixture.largeQuadratic;
  const [start, control, end] = points.map(point => point.join(" "));
  const markup = `<svg width="${millimetres[0]}mm" height="${millimetres[1]}mm" viewBox="0 0 ${viewBox[0]} ${viewBox[1]}"><path d="M ${start} Q ${control} ${end}" fill="none" stroke="black"/></svg>`;
  const lines = new TextDecoder().decode(writeIconDxf(markup)).trimEnd().split("\n");
  const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
  const entity = groups.findIndex(([code, value]) => code === 0 && value === "LWPOLYLINE");
  const endEntity = groups.findIndex(([code], index) => index > entity && code === 0);
  const coordinates = groups.slice(entity + 1, endEntity).filter(([code]) => code === 10 || code === 20).map(([, value]) => Number(value));
  const actual = Array.from({ length: coordinates.length / 2 }, (_, index) => new Vector2(coordinates[2 * index]!, coordinates[2 * index + 1]!));
  const converted = points.map(([x, y]) => new Vector2(x! * millimetres[0]! / viewBox[0]!, (viewBox[1]! - y!) * millimetres[1]! / viewBox[1]!));
  const oracle = new QuadraticBezierCurve(converted[0]!, converted[1]!, converted[2]!);
  expect(actual.length).toBeGreaterThan(17);
  for (let index = 0; index < actual.length - 1; index++) {
    const midpoint = actual[index]!.clone().add(actual[index + 1]!).multiplyScalar(0.5);
    expect(midpoint.distanceTo(oracle.getPoint((index + 0.5) / (actual.length - 1)))).toBeLessThanOrEqual(toleranceMm);
  }
});

test("rejects quadratic curves that exceed the bounded subdivision budget", () => {
  const markup = `<svg width="1000000000mm" height="1000000000mm" viewBox="0 0 10 10"><path d="M1,8Q5,0 9,8" fill="none" stroke="black"/></svg>`;
  expect(() => writeIconDxf(markup)).toThrow("DXF quadratic curve exceeds subdivision limit");
});


test("group opacity warns only for multiple painted contributions", () => {
  for (const sample of fixture.groupOpacity) {
    let warnings = 0;
    const markup = `<svg width="10mm" height="10mm" viewBox="0 0 10 10">${sample.content}</svg>`;
    const bytes = writeIconDxf(markup, () => warnings++);
    expect(bytes.length).toBeGreaterThan(0);
    expect(warnings).toBe(sample.warning ? 1 : 0);
  }
});


test("cooperative DXF bytes and warnings match the synchronous writer", async () => {
  for (const sample of fixture.groupOpacity) {
    const markup = `<svg width="10mm" height="10mm" viewBox="0 0 10 10">${sample.content}</svg>`;
    let syncWarnings = 0, asyncWarnings = 0;
    const expected = writeIconDxf(markup, () => syncWarnings++);
    const actual = await writeIconDxfCooperatively(markup, { signal: new AbortController().signal, yieldToHost: async () => {} }, () => asyncWarnings++);
    expect(actual).toEqual(expected);
    expect(asyncWarnings).toBe(syncWarnings);
  }
});


test("chunked cooperative serialization preserves a large drawing byte for byte", async () => {
  const path = "M1,1" + Array(10000).fill("L8,8L1,1").join("");
  const markup = `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="${path}" fill="none" stroke="black"/></svg>`;
  let yields = 0;
  const actual = await writeIconDxfCooperatively(markup, { signal: new AbortController().signal, yieldToHost: async () => { yields++; } });
  expect(yields).toBeGreaterThan(100);
  expect(actual).toEqual(writeIconDxf(markup));
});


test("large elliptical fill clips meet the physical tolerance", () => {
  const { markup, radiusMm, toleranceMm } = fixture.largeClip;
  const lines = new TextDecoder().decode(writeIconDxf(markup)).trimEnd().split("\n");
  const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
  const start = groups.findIndex(([code, value]) => code === 0 && value === "HATCH");
  const end = groups.findIndex(([code], index) => index > start && code === 0);
  const vertices = groups.slice(start, end).filter(([code]) => code === 10 || code === 20).slice(2).map(([, value]) => Number(value));
  const points = Array.from({ length: vertices.length / 2 }, (_, i) => [vertices[2 * i]!, vertices[2 * i + 1]!] as const);
  expect(points.length).toBeGreaterThan(512);
  for (let i = 0; i < points.length; i++) {
    const a = points[i]!, b = points[(i + 1) % points.length]!;
    const distance = Math.hypot((a[0] + b[0]) / 2 - radiusMm, (a[1] + b[1]) / 2 - radiusMm);
    expect(radiusMm - distance).toBeLessThanOrEqual(toleranceMm);
  }
});


test("refuses an ellipse clip that exceeds the subdivision budget", () => {
  const markup = fixture.largeClip.markup.replace("8000mm", "1000000000mm");
  expect(() => writeIconDxf(markup)).toThrow("DXF ellipse clip exceeds subdivision limit");
});

test("custom stroke widths use legal DXF lineweights on editable centerlines", () => {
  for (const { width, lineweight } of lineweights.cases) {
    const markup = `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M1,2L9,8" fill="none" stroke="black" stroke-width="${width}"/></svg>`;
    const lines = new TextDecoder().decode(writeIconDxf(markup)).trimEnd().split("\n");
    const groups = Array.from({ length: lines.length / 2 }, (_, index) => [Number(lines[2 * index]), lines[2 * index + 1]!] as const);
    const start = groups.findIndex(([code, value]) => code === 0 && value === "LWPOLYLINE");
    const end = groups.findIndex(([code], index) => index > start && code === 0);
    const entity = groups.slice(start, end);
    expect(entity.find(([code]) => code === 370)?.[1]).toBe(String(lineweight));
    expect(entity.findIndex(([code]) => code === 370)).toBeLessThan(entity.findIndex(([code, value]) => code === 100 && value === "AcDbPolyline"));
    expect(entity.filter(([code]) => code === 10 || code === 20).map(([, value]) => Number(value))).toEqual([1, 8, 9, 2]);
  }
});
