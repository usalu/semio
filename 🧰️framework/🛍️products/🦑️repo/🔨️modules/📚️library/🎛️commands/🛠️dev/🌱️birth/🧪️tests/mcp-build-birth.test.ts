import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../📨️mcp/🔣️.json";
import { rootCommandFreshCapabilitiesV1, rootDevMcpBuildRequestV1 } from "../../../../📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts";
import { resolve } from "node:path";
import cases from "./mcp-build-birth.json";
import { rootDevMcpBuildRequestsV1, rootDevMcpFreshCapabilitiesV1 } from "../🟦️.ts";
import { MCP_BINARY_TARGET, mcpStagingTargetV1 } from "../../../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🎯️staging/🟦️.ts";

test("only the exact finite MCP build route issues its native target", () => {
 const db = new Database(":memory:");
 const validate = new Ajv().compile(schema.$defs.McpBuildRequest);
 const query = db.query("SELECT json_array_length(?1)=4 AND json_extract(?1,?2)=?3 AND json_extract(?1,?4)=?5 AND json_extract(?1,?6)=?7 AND json_extract(?1,?8)=?9 AS selected");
 try { for (const row of cases) {
  expect(Boolean((query.get(JSON.stringify(row.argv),"$[0]","dev","$[1]","mcp","$[2]","build","$[3]","os") as {selected:number}).selected)).toBe(row.selected);
  expect(validate(row.argv)).toBe(row.selected);
  expect(rootDevMcpBuildRequestV1(row.argv)).toBe(row.selected);
  for (const mode of ["prototype", "release"] as const) expect(rootDevMcpBuildRequestsV1(row.argv,mode)).toEqual(row.selected ? [["run",mcpStagingTargetV1(MCP_BINARY_TARGET,mode),"--output=stream"]] : null);
 } } finally { db.close(); }
});

test("MCP build inherits the same native resources and producer descendants as stdio", async () => {
 const root=resolve(import.meta.dirname,"../../../../../../../../..");
 for (const mode of ["prototype", "release"] as const) {
  const a=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:mode}) as any;
  const b=await rootDevMcpFreshCapabilitiesV1(root,["dev","mcp","stdio","os"],{SEMIO_BUILD_MODE:mode}) as any;
  expect(a.buildMode).toBe(mode); expect(a.native).toEqual(b.native);
  expect(a.launches.filter((x:string[])=>x[1]==="run")).toEqual(b.launches.filter((x:string[])=>x[1]==="run"));
  expect(a.launches).toContainEqual(["repo","dev","mcp","build","os"]);
  const rootBirth=await rootCommandFreshCapabilitiesV1(root,["dev","mcp","build","os"],{SEMIO_BUILD_MODE:mode}) as any;
  expect(rootBirth).toEqual(a);
 }
});
