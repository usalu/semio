/** 💻️ `os` and `semio` commands: headless OS studio run and the `.semio` file processor.
 * @see 📜️script.ts
 */
import { buildBudgetMs } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { runCmd } from "../../🏃️process/🟦️.ts";
import { getWorkspaceRoot } from "../../🗂️workspaces/🟦️.ts";
import { Script,withScriptInvocationSignalV1,scriptInvocationEnvironment } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { join,resolve } from "node:path";
import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {withRepositoryResidentWatcherV1} from "../../⚡️caching/🚀️bootstrap/🛠️tools/🟦️.ts";
import {buildOsRunnerV1} from "./👁️watch/🏗️build/🟦️.ts";
import {superviseStudioWatchV1} from "./👁️watch/🧵️supervision/🟦️.ts";

//#region 🔖️OsScript
/** ⚙️ Supplies the runner's authored host policy unless the caller chose one. */
export function osRunArgumentsV1(args: readonly string[], policy: string): string[] {
  return args.includes("--host-driver-policy") ? [...args] : [...args, "--host-driver-policy", policy];
}

/** 🗂️ Resolves the same positional bundle accepted by the runner, skipping option values. */
export function osWatchBundleV1(args:readonly string[],cwd:string):string{
 let bundle:string|undefined;
 for(let i=0;i<args.length;i++){
  const arg=args[i]!;
  if(["--host-driver-policy","--node","--param","--policy"].includes(arg)){if(++i>=args.length)throw Error(arg+" requires a value");continue;}
  if(arg==="--watch"||arg==="--dry")continue;
  if(arg.startsWith("--"))throw Error("Unknown OS run option: "+arg);
  bundle=arg;
 }
 if(!bundle)throw Error("OS watch requires a studio bundle");
 return resolve(cwd,bundle);
}

/** 🕸️Headless OS studio commands — computes a workflow without a UI (`os run <bundle>.studio`). */
export class OsScript extends Script {
  async run(segments: string[]): Promise<void> {
    const sub = segments[0];
    if (sub === "run") {
      const rest = segments.slice(1);
      const repoRoot = getWorkspaceRoot();
      const watch = rest.includes("--watch");
      const policy = join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🎚️config/🏛️host-driver-policy.json");
      const args=osRunArgumentsV1(rest,policy),env={...process.env,SEMIO_REPO_ROOT:repoRoot};
      if(!watch){runCmd("cargo",["run","-p","semio-os-run","--",...args],{cwd:this.root,env,budgetMs:buildBudgetMs()});return;}
      const bundle=osWatchBundleV1(rest,this.root),abort=new AbortController(),cancel=()=>abort.abort();
      this.invocation.control.signal.addEventListener("abort",cancel,{once:true});process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
      if(this.invocation.control.signal.aborted)cancel();
      try{
        await withScriptInvocationSignalV1(this.invocation,abort.signal,async invocation=>{
          const environment=scriptInvocationEnvironment(invocation,env);
          const executable=await buildOsRunnerV1(this.root,environment,invocation.control.signal,buildBudgetMs());
          const control=scriptCompilerAdmissionControlV1(invocation,"os:watch",0);
          await withRepositoryResidentWatcherV1(repoRoot,invocation,control,async watcher=>{
            await superviseStudioWatchV1({watcher,executable,bundle,cwd:this.root,args,env:environment,signal:invocation.control.signal});
          });
        });
      }finally{this.invocation.control.signal.removeEventListener("abort",cancel);process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
      return;
    }
    console.error(`[os] unknown subcommand ${JSON.stringify(sub)}`);
    process.exit(1);
  }
}
//#endregion 🔖️OsScript

//#region 🔖️SemioScript
/** 🧬 Universal `.semio` file processor (`inspect`, `verify`, `open`, `convert`). */
export class SemioScript extends Script {
  run(segments: string[]): void {
    if (segments.length === 0) {
      console.error("[semio] usage: repo ./📜️script.ts semio <inspect|verify|open|convert> <path>");
      process.exit(1);
    }
    runCmd("cargo", ["run", "-p", "semio-os-kernel", "--features", "native-bin", "--bin", "semio", "--", ...segments], {
      cwd: this.root,
      budgetMs: buildBudgetMs(),
    });
  }
}
//#endregion 🔖️SemioScript
