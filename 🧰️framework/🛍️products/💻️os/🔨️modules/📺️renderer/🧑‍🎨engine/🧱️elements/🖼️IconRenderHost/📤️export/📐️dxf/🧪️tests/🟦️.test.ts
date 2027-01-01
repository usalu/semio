import {test,expect} from "bun:test";
import { QuadraticBezierCurve, Vector2 } from "three";
import fixture from "./🔣️.json" with {type:"json"};
import {writeIconDxf} from "../🟦️.ts";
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
