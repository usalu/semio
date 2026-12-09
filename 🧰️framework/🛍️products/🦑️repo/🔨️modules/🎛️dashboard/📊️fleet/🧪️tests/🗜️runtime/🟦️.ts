import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1,FLEET_DASHBOARD_RUNTIME_FILE_V1,FLEET_DASHBOARD_RUNTIME_SOURCE_V1,fleetDashboardRuntimeSubsetV1,fleetDashboardRuntimeTextV1} from "../../../🧬️schema/📊️fleet/🗜️runtime/🟦️.ts";

const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const runtime=read(FLEET_DASHBOARD_RUNTIME_FILE_V1);

test("the checked-in runtime subset is exactly what the generator writes from the full schema",()=>{
 expect(readFileSync(FLEET_DASHBOARD_RUNTIME_FILE_V1,"utf8")).toBe(fleetDashboardRuntimeTextV1());
 expect(runtime).toEqual(fleetDashboardRuntimeSubsetV1());
});

test("every embedded definition equals the full schema definition",()=>{
 const full=read(FLEET_DASHBOARD_RUNTIME_SOURCE_V1).definitions;
 expect(Object.keys(runtime.definitions)).toEqual([...FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1]);
 for(const name of FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1) expect(runtime.definitions[name]).toEqual(full[name]);
});

test("the Rust model reads only definitions the subset carries",()=>{
 const source=readFileSync(fileURLToPath(new URL("../../📐️model/🦀️.rs",import.meta.url)),"utf8");
 const names=[...source.matchAll(/definition\("(\w+)"\)/g)].map(match=>match[1]!);
 expect(names.length).toBeGreaterThan(0);
 for(const name of names) expect(FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1 as readonly string[]).toContain(name);
 expect(source).not.toMatch(/include_str!\("\.\.\/\.\.\/🧬️schema\/📊️fleet\/🔣️\.json"\)/);
});
