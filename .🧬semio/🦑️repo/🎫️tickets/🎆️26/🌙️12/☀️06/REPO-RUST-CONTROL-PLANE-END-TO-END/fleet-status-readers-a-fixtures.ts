import {writeFileSync} from "node:fs";
import {fleetFactOfSnapshotV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";

const job=(key:string,extra:object={})=>({jobId:key,key,class:"command",priority:"normal",depth:0,owner:"a",agents:["a","b"],tickets:2,reserveMegabytes:512,waitedMs:12345,...extra});
const snapshots=[
 {version:1,atMs:1,hostBudgetMegabytes:14336,reservedMegabytes:512,running:[job("run",{runMs:90500,progress:{phase:"compile",done:3,total:9},stopping:true})],queued:[job("wait",{position:1})],perAgentShare:{"10":{running:0,queued:0,served:1,share:0.005},"2":{running:1,queued:0,served:4,share:0.125},a:{running:0,queued:0,served:7,share:0.245},b:{running:0,queued:1,served:20,share:0.625}},finished:[]},
 {version:1,atMs:1,hostBudgetMegabytes:100,reservedMegabytes:0,running:[],queued:[],perAgentShare:{},finished:[]},
];
const cases=snapshots.map(snapshot=>({snapshot,expected:fleetFactOfSnapshotV1(snapshot as never)}));
writeFileSync(`${process.cwd()}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🗓️scheduler/🧪️tests/🔣️.json`,JSON.stringify({version:1,cases},null,1)+"\n");
console.log("cases",cases.length);
