import {expect,test} from "bun:test";
import {staleOwnerRowsReportV1} from "../🟦️.ts";

const rows=[{kind:"file",path:"a"},{kind:"global",path:"g"},{kind:"analysis",path:"x".repeat(500)},{kind:"analysis",path:"b"},{kind:"analysis",path:"c"}];
const oracle=(stale:readonly {kind:string;path:string}[])=>{const kinds:Record<string,number>={};for(const row of stale)kinds[row.kind]=(kinds[row.kind]??0)+1;return kinds;};

test("a memo with stale rows is reported once with the count, the kinds and a bounded sample",async()=>{
  const lines:string[]=[],stale=rows.slice(1);
  await staleOwnerRowsReportV1({owner:"o",source:"memo",rows,hold:async collect=>{stale.forEach(collect);return false;},write:line=>lines.push(line)});
  expect(lines.length).toBe(1);
  const report=JSON.parse(lines[0]!.replace("[graph-owner-stale] ",""));
  expect(report).toMatchObject({version:1,owner:"o",source:"memo",rows:5,stale:4,kinds:oracle(stale)});
  expect(report.sample.length).toBe(3);expect(report.sample[1].path.length).toBe(200);
});

test("a memo whose rows all hold, or whose check fails, says nothing",async()=>{
  const lines:string[]=[];
  await staleOwnerRowsReportV1({owner:"o",source:"checkpoint",rows,hold:async()=>true,write:line=>lines.push(line)});
  await staleOwnerRowsReportV1({owner:"o",source:"checkpoint",rows,hold:async()=>{throw Error("aborted");},write:line=>lines.push(line)});
  expect(lines).toEqual([]);
});

test("the report names the request of the memo, so an owner asked with growing inputs shows as several keys",async()=>{
  const lines:string[]=[];
  await staleOwnerRowsReportV1({owner:"o",source:"memo",rows,request:{targets:["generate"],inputs:["default","nativeSources"]},hold:async collect=>{collect(rows[1]!);return false;},write:line=>lines.push(line)});
  await staleOwnerRowsReportV1({owner:"o",source:"memo",rows,hold:async collect=>{collect(rows[1]!);return false;},write:line=>lines.push(line)});
  expect(JSON.parse(lines[0]!.replace("[graph-owner-stale] ","")).request).toEqual({targets:["generate"],inputs:["default","nativeSources"]});
  expect("request" in JSON.parse(lines[1]!.replace("[graph-owner-stale] ",""))).toBe(false);
});
