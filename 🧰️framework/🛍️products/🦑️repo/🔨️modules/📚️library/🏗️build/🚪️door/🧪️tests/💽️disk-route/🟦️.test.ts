import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import vectors from "./🔣️.json";
import {planBuildDoorV1} from "../../🟦️.ts";
import {diskDiagnosticArgumentsV1} from "../../../🌡️host-capacity/🧹️disk-recovery/🩺️diagnostic/🟦️.ts";
import catalogue from "../../../⚙️operations/🔣️catalog.json";
import {normalizeBuildOptionsV1} from "../../../⚙️operations/🔤️options/🟦️.ts";
test("cache disk is routed through the closed public door with its declared options",()=>{using db=new Database(":memory:");const allowed=db.query("select count(*) as n from json_each(?) where json_extract(value,'$.name')=?"),cache=catalogue.operations.find(x=>x.name==="cache")!;for(const row of vectors.cases){const outcome=planBuildDoorV1(row.args,{SEMIO_LANGUAGE:"en"});expect(outcome.route.kind).toBe(row.route);expect((allowed.get(JSON.stringify(cache.subcommands),row.args[1]) as {n:number}).n).toBe(row.route==="full"?1:0)}const normalized=normalizeBuildOptionsV1(["cache","disk","--deadline","8","--inodes","--json"]);expect(diskDiagnosticArgumentsV1(normalized.slice(2))).toEqual({json:true,inodes:true,deadlineMilliseconds:8000});expect(()=>diskDiagnosticArgumentsV1(["--bogus"])).toThrow();expect(()=>diskDiagnosticArgumentsV1(["--deadline=0"])).toThrow();expect(()=>diskDiagnosticArgumentsV1(["--deadline=301"])).toThrow();});
