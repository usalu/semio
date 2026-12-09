/** 📍️ Contract: the cache server governor reads the memory of its process through the shared footprint probe: the native macOS port, Linux `smaps_rollup` (proportional plus swapped proportional set size, equal to the independent Python model), the resident set elsewhere and when a platform read fails.
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {remoteCacheFootprintMeasureV1} from "../../🟦️.ts";

const smaps=resolve(import.meta.dir,"🧫️smaps.txt");

test("The Linux footprint is the proportional plus swapped proportional set size of the rollup, as the Python model reads it",async()=>{
 const python=process.env.SEMIO_TEST_PYTHON_BINARY??Bun.which("python3")??"python3",done=Bun.spawnSync([python,"-I",resolve(import.meta.dir,"🐍️oracle/🐍️.py"),smaps]);
 expect(done.exitCode).toBe(0);
 const measure=await remoteCacheFootprintMeasureV1("linux",{readSmaps:()=>readFileSync(smaps,"utf8")});
 expect(measure!()).toBe(Number(new TextDecoder().decode(done.stdout).trim()));
});

test("The macOS footprint is what the native port answers for this process, and an unreadable port falls back to the resident set",async()=>{
 const asked:number[]=[],measure=await remoteCacheFootprintMeasureV1("darwin",{darwin:{footprint:pid=>{asked.push(pid);return 6_000_000_000;}}});
 expect(measure!()).toBe(6_000_000_000);
 expect(asked.every(pid=>pid===process.pid)).toBe(true);
 for(const ports of [{darwin:null},{darwin:{footprint:()=>null}}]){
  const fallback=await remoteCacheFootprintMeasureV1("darwin",ports);
  expect(fallback!()).toBeGreaterThan(0);
 }
 expect((await remoteCacheFootprintMeasureV1("linux",{readSmaps:()=>"no fields"}))!()).toBeGreaterThan(0);
 expect((await remoteCacheFootprintMeasureV1("win32"))!()).toBeGreaterThan(0);
});
