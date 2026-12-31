import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import describeSchema from "../../../🌐️browser-describe/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { rootDevBrowserModeV1, rootDevBrowserFreshCapabilitiesV1 } from "../🟦️.ts";

test("browser root modes match the neutral relational cases and retain original authority", async () => {
 const db = new Database(":memory:");
 try {
  for (const row of fixture.cases) {
   const environment = row.environment ? { SEMIO_BUILD_MODE: row.environment } : {};
   const expected = db.query("select case when ?1 then null else ?2 end mode").get(Number(row.refused || row.unrelated), row.mode ?? null) as { mode: string | null };
   if (row.refused) { expect(() => rootDevBrowserModeV1(row.argv, environment)).toThrow(); continue; }
   expect(rootDevBrowserModeV1(row.argv, environment)).toBe(expected.mode);
   const actual = await rootDevBrowserFreshCapabilitiesV1(process.cwd(), row.argv, environment);
   if (row.unrelated) expect(actual).toBeNull();
   else { expect(actual?.buildMode).toBe(row.mode!); expect(actual?.arguments).toEqual(["repo", ...row.argv]); expect(actual?.launches).toEqual([["repo",...row.argv]]); }
  }
 } finally { db.close(); }
});

test("inherited caller must authorize the same browser request and mode", async () => {
 const argv = ["dev", "browser-assets", "release"], original = await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, {});
 const environment = { SEMIO_SCRIPT_CAPABILITIES: JSON.stringify(original), SEMIO_BUILD_MODE: "release" };
 expect((await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, environment))?.buildMode).toBe("release");
 await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(), ["dev", "browser-build", "flow", "release"], environment)).rejects.toThrow();
 await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(), ["dev", "browser-assets", "prototype"], environment)).rejects.toThrow();
 const describe = ["dev","browser-describe","energy","stdio-binary","stdio"], issued = await rootDevBrowserFreshCapabilitiesV1(process.cwd(),describe,{});
 const inherited={SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(issued),SEMIO_BUILD_MODE:"release"};
 expect((await rootDevBrowserFreshCapabilitiesV1(process.cwd(),describe,inherited))?.arguments).toEqual(["repo",...describe]);
 await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(),["dev","browser-describe","energy"],inherited)).rejects.toThrow();
});

test("descriptor route validity agrees with Ajv on neutral cases",()=>{
 const valid=new Ajv({strict:true}).compile(describeSchema);
 for(const row of fixture.cases.filter(row=>row.argv[1]==="browser-describe"&&!row.environment)){
  if(valid(row.argv.slice(2)))expect(rootDevBrowserModeV1(row.argv,{})).toBe("release");
  else expect(()=>rootDevBrowserModeV1(row.argv,{})).toThrow();
 }
});

test("descriptor Original accepts precisely declared release options", async () => {
 const db=new Database(":memory:");
 const isSelection=new Ajv({strict:true}).compile(describeSchema);
 try {
  for(const row of fixture.describeOptions){
   const relative=row.arguments.findIndex(value=>value==="--snapshot-root"), placement=row.arguments.filter(value=>value.startsWith("--compiler-placement="));
   const parts=row.arguments.filter(value=>!placement.includes(value)), at=parts.indexOf("--snapshot-root"), ids=at<0?parts:parts.slice(0,at);
   const oracle=db.query("select ?1 and ?2<=1 and ?3 and (?4=-1 or (?4=?5-2 and ?6)) accepted").get(Number(isSelection(ids)),placement.length,Number(placement.every(value=>value==="--compiler-placement=repository")),at,parts.length,Number(relative>=0&&parts[at+1]==="<workspace>")) as {accepted:number};
   expect(Boolean(oracle.accepted),row.arguments.join(" ")).toBe(row.accepted);
   const argv=["dev","browser-describe",...row.arguments.map(value=>value==="<workspace>"?process.cwd():value)];
   if(!row.accepted){expect(()=>rootDevBrowserModeV1(argv,{})).toThrow();continue;}
   expect(rootDevBrowserModeV1(argv,{})).toBe("release");
   const original=await rootDevBrowserFreshCapabilitiesV1(process.cwd(),argv,{});
   expect(original?.arguments).toEqual(["repo",...argv]);
  }
 } finally {db.close();}
});

test("browser pack issues release authority only for its exact arguments", async () => {
 const argv = ["dev", "browser-pack", "draw", "input", "candidate"];
 const issued = await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, {});
 expect(issued?.buildMode).toBe("release"); expect(issued?.arguments).toEqual(["repo", ...argv]);
 expect(() => rootDevBrowserModeV1([...argv, "extra"], {})).toThrow();
 expect(() => rootDevBrowserModeV1(["dev", "browser-pack", "../draw", "input", "candidate"], {})).toThrow();
});

test("raw pack refuses authority for a different product, destination, or mode", async () => {
 const argv = ["dev", "browser-pack", "cad", "source", "output", "--raw"];
 const original = await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, {});
 const environment = { SEMIO_SCRIPT_CAPABILITIES: JSON.stringify(original), SEMIO_BUILD_MODE: "release" };
 expect((await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, environment))?.arguments).toEqual(["repo", ...argv]);
 await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(), ["dev", "browser-pack", "bim", ...argv.slice(3)], environment)).rejects.toThrow();
 await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(), [...argv.slice(0, 4), "another", "--raw"], environment)).rejects.toThrow();
 expect(() => rootDevBrowserModeV1(argv, { SEMIO_BUILD_MODE: "prototype" })).toThrow();
});
