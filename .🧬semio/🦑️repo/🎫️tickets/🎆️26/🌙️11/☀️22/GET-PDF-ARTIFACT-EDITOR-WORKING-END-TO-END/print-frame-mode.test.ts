import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
test("required print defaults to two-sheet receipt and optional wrapper selects repeated mode",()=>{
 const journey=readFileSync(join(import.meta.dir,"print-frame-journey.ts"),"utf8"),wrapper=readFileSync(join(import.meta.dir,"print-frame-sealed.ts"),"utf8");
 expect(journey).toContain('process.env.PDF_PRINT_FRAME_REPEAT==="1"');
 expect(journey).toContain('repeat?"2,1,2":""');
 expect(journey).toContain('repeat?[1,0,1]:[0,1]');
 expect(journey).toContain('e.page0=pages[0];e.page1=pages[1]');
 expect(wrapper).toContain('PDF_PRINT_FRAME_REPEAT:"1"');
});

test("required plan strips ambient repeat and optional wrapper explicitly restores it",async()=>{
 const {plan,jobEnvironment}=await import("./static-acceptance-plan.mjs");
 const jobs=plan(["--site","candidate","--run","test","--gates","print-frame","--site-seal","seal"]).jobs;
 expect(jobs.map((j:any)=>j.name)).toEqual(["print-frame-en","print-frame-de"]);
 for(const job of jobs){const env=jobEnvironment(job,{PDF_PRINT_FRAME_REPEAT:"1"},"http://127.0.0.1:1234/","run/"+job.name,"fixtures");expect(env.PDF_PRINT_FRAME_REPEAT).toBeUndefined()}
 const optional=jobEnvironment({script:"print-frame-journey.ts",env:{PDF_PRINT_FRAME_REPEAT:"1"}},{},"http://127.0.0.1:1234/","run/browser","fixtures");expect(optional.PDF_PRINT_FRAME_REPEAT).toBe("1");
});
