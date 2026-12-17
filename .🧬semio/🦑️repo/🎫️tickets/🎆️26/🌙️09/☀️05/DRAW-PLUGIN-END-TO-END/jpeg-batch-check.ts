import {dirname,join,resolve} from "node:path";
const d=import.meta.dir,lane=resolve(".cache/b/r/m/u/l/p2eb5c/debug/build"),out=join(d,"🗑️generated","jpeg-paged");
const dirs=new Set<string>();for await(const file of new Bun.Glob("**/*.{rmeta,dylib}").scan(lane))dirs.add(dirname(join(lane,file)));
const job=join(lane,"semio-framework-job/5e190042a7b85d09/out/libsemio_framework_job-5e190042a7b85d09.rmeta");if(!await Bun.file(job).exists())throw Error("job receipt absent");
const compiler=process.env.DRAW_VIEWER_RUSTC;if(!compiler)throw Error("missing pinned compiler");
const args=["--edition=2021","-Awarnings","--crate-type=lib","--crate-name","retirement_batch_fragment","--emit=metadata",join(out,"retirement-batch-fragment.rs"),"-o",join(out,"libretirement_batch_fragment.rmeta"),...[...dirs].map(p=>"-Ldependency="+p),"--extern","semio_framework_job="+job];
const build=Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});if(build.exitCode!==0)process.exit(build.exitCode??1);console.log("exact staged loop compiled against real StepContext");
