import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {arch,cpus,hostname,platform,tmpdir,totalmem} from "node:os";
import {dirname,join} from "node:path";
import roots from "./typecheck-worker-roots.json" with {type:"json"};

/** 📏️ Measures the native compiler on this machine over the heaviest measured selection and holds it to the memory a worker books for it. Needs macOS (`/usr/bin/time -l`). */
test("the native type check of the heaviest selection stays inside its booking",()=>{
 let root=import.meta.dir;while(!existsSync(join(root,"MODULE.bazel"))&&dirname(root)!==root)root=dirname(root);root=realpathSync(root);
 const area=mkdtempSync(join(realpathSync(tmpdir()),"tc-worker-")),compiler=join(root,"node_modules/@typescript",`typescript-${platform()}-${arch()}`,"lib/tsc"),files=roots.map(file=>join(root,file)).filter(file=>existsSync(file));
 try{
  const configuration=join(area,"tsconfig.json");
  writeFileSync(configuration,JSON.stringify({extends:join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/tsconfig.json"),compilerOptions:{noEmit:true,incremental:false,pretty:false,typeRoots:[join(root,"node_modules/@types")]},include:[],files}));
  const run=spawnSync("/usr/bin/time",["-l",compiler,"--checkers","1","--extendedDiagnostics","-p",configuration],{cwd:root,encoding:"utf8",maxBuffer:1<<28,env:{...process.env,GOMEMLIMIT:"3192MiB"}});
  const value=(pattern:RegExp):number=>Number(pattern.exec(run.stderr+run.stdout)?.[1]??NaN),peak=Math.round(value(/(\d+)\s+peak memory footprint/u)/1048576);
  console.log("TYPECHECK-WORKER "+JSON.stringify({host:hostname(),cores:cpus().length,memoryMegabytes:Math.round(totalmem()/1048576),version:spawnSync(compiler,["--version"],{encoding:"utf8"}).stdout.trim(),roots:files.length,missing:roots.length-files.length,programFiles:value(/^Files:\s+(\d+)/mu),errors:run.stdout.split("\n").filter(line=>line.includes(": error TS")).length,peakMegabytes:peak,seconds:value(/([\d.]+)\s+real/u),cpuSeconds:value(/([\d.]+)\s+user/u),exit:run.status}));
  expect(run.status).not.toBeNull();expect(files.length).toBeGreaterThan(90);expect(peak).toBeGreaterThan(500);expect(peak).toBeLessThanOrEqual(3192);
 }finally{rmSync(area,{recursive:true,force:true});}
},600000);
