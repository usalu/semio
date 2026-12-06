import {afterAll,expect} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";

const observer=process.env.SEMIO_PROOF_STAGE_OVERLAY_OBSERVER!;
const fixture=process.env.SEMIO_PROOF_STAGE_OVERLAY_TEST!;
const trace=process.env.SEMIO_STAGE_BENCH_TRACE!;
await writeFile(trace,"");
process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=observer;
await import(pathToFileURL(fixture).href);
afterAll(async()=>{
 const rows=(await readFile(trace,"utf8")).split("\n").filter(Boolean).map(line=>JSON.parse(line));
 expect(rows.length).toBeGreaterThan(0);
 expect(rows.some(row=>row.stable>=2&&row.paths===row.stable)).toBe(true);
 console.log(JSON.stringify({retainedStageNativeCohorts:rows}));
});
