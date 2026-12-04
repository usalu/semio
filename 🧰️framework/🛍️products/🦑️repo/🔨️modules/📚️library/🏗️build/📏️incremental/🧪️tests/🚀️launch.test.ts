import {expect,test} from "bun:test";
import {join} from "node:path";
import {incrementalCliArgumentsV1,incrementalCliPortsV1} from "../🏃️runner/🟦️.ts";

test("incremental build commands select the build door while native verbs keep their route",()=>{
 for(const verb of ["run","graph"]){
  const launch=incrementalCliArgumentsV1("/checkout","bazel",[verb,"a:b"],{SEMIO_REPO_BINARY:"chosen"});
  expect(launch).toEqual({command:"chosen",args:["--tool=bazel",verb,"a:b"],environment:{SEMIO_WORKSPACE_ROOT:"/checkout",REPO_ROOT:"/checkout"}});
 }
 expect(incrementalCliArgumentsV1("/checkout","neutral",["ticket","list"],{})).toEqual({command:"repo",args:["--repo","/checkout","ticket","list"],environment:{}});
});

test("incremental graph forwards the disposable workspace to its child",async()=>{
 let seen:unknown;const host={root:"/checkout",scratch:"/scratch",environment:{SEMIO_WORKSPACE_ROOT:"/old",REPO_ROOT:"/old",SEMIO_SOURCE_SNAPSHOT_ROOT:"/snapshot"},signal:new AbortController().signal,run:async(command:string,args:string[],cwd:string,environment:Record<string,string>)=>{seen={command,args,cwd,environment};throw Error("captured");}};
 const ports=incrementalCliPortsV1(host as never);
 await expect(ports.slice({target:"a:b",mutation:{file:"src"}} as never,"nx")).rejects.toThrow("captured");
 expect(seen).toEqual({command:"repo",args:["--tool=nx","graph",`--file=${join("/scratch","graph.json")}`],cwd:"/checkout",environment:{BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",SEMIO_WORKSPACE_ROOT:"/checkout",REPO_ROOT:"/checkout"}});
});
