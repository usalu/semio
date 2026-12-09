import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {HELP_SNAPSHOT_FILE_V1,helpSnapshotTextV1} from "../🧫️fixtures/📖️help/🟦️.ts";

test("the checked-in help snapshot is exactly what its generator writes",()=>{
 expect(readFileSync(HELP_SNAPSHOT_FILE_V1,"utf8")).toBe(helpSnapshotTextV1());
});

test("the snapshot names every command and subcommand in both languages",()=>{
 const {snapshots}=JSON.parse(helpSnapshotTextV1()) as {snapshots:Record<string,Record<string,string[]>>};
 expect(Object.keys(snapshots)).toEqual(["en","de"]);
 expect(Object.keys(snapshots.en!)).toEqual(Object.keys(snapshots.de!));
 expect(snapshots.en!["fleet collect"]!.join("\n")).toContain("cache-images");
});
