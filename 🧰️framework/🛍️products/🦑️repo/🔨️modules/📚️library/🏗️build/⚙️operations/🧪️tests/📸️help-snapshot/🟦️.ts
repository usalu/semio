import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {HELP_SNAPSHOT_FILE_V1,helpSnapshotTextV1} from "../🧫️fixtures/📖️help/🟦️.ts";
import requests from "../🧫️fixtures/📖️help/requests.json" with {type:"json"};
import {buildHelpForArgumentsV1} from "../../📖️help/🟦️.ts";

test("the checked-in help snapshot is exactly what its generator writes",()=>{
 expect(readFileSync(HELP_SNAPSHOT_FILE_V1,"utf8")).toBe(helpSnapshotTextV1());
});

test("the snapshot names every command and subcommand in both languages",()=>{
 const {snapshots}=JSON.parse(helpSnapshotTextV1()) as {snapshots:Record<string,Record<string,string[]>>};
 expect(Object.keys(snapshots)).toEqual(["en","de"]);
 expect(Object.keys(snapshots.en!)).toEqual(Object.keys(snapshots.de!));
 expect(snapshots.en!["fleet collect"]!.join("\n")).toContain("cache-images");
});

test("graph help describes the defaults by query scope",()=>{
 const {snapshots}=JSON.parse(helpSnapshotTextV1());
 for(const [language,words] of Object.entries({
  en:["the default for whole-graph and native single-project queries","The managed runtime defaults to fresh for queries naming one literal project"],
  de:["der Standard für Abfragen des gesamten Graphen und für native Einzelprojektabfragen","Die verwaltete Laufzeit verwendet fresh als Standard für Abfragen mit einem konkreten Projektnamen"]
 })){
  for(const name of ["graph","show","show projects","show project","show targets"]){
   const help=snapshots[language][name].join("\n");
   for(const phrase of words)expect(help).toContain(phrase);
  }
 }
});

test("argument variants select the same authored help page",()=>{
 const {snapshots}=JSON.parse(helpSnapshotTextV1()) as {snapshots:Record<string,Record<string,string[]>>};
 for(const [language,pages] of Object.entries(snapshots)){
  for(const {args,page} of requests){
   expect(buildHelpForArgumentsV1(args,{SEMIO_LANGUAGE:language})).toBe(pages[page]!.join("\n"));
  }
 }
});
