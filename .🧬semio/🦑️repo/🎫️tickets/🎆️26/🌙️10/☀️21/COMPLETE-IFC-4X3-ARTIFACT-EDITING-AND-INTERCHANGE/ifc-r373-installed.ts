import assert from "node:assert/strict";
import {resolve} from "node:path";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {inspectIfcSourceJournal} from "./ifc-source-stage-journal.ts";

/** 🧾 Captures the published R373 files and their authenticated predecessor. */
export async function captureR373SourceCut(){
 const rows=await inspectIfcSourceJournal({root:process.cwd(),journal:resolve(import.meta.dirname,"🗑️generated/r373-publish/source"),
  pin:"7ac5325b0883d96d129c37ec11e622196b44a673492f73ce2018eb2e7fd82d44",
  receipt:"c753d0b2859111f3141fffcb81ebaffd65318c51ed371a25d8246bd8befe1cb4"});
 assert.ok(rows.every(row=>row.live===row.entry.after));
 const prior=new Map(rows.map(row=>[row.target,row.prior?.toString("utf8")]));
 const baseline=new Map(rows.map(row=>[row.target,row.next.toString("utf8")]));
 const {installed,predecessor,receipt}=captureInstalledR372(file=>prior.has(file)?prior.get(file):readR372Ordinary(file));
 return {installed,baseline,predecessor,receipt};
}
