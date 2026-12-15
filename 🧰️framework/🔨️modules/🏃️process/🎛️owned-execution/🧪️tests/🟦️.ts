import {registeredToolExecutableV1} from "../../🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import heartbeatSchema from "../🧬️schema/📣️heartbeat.json";
import exitSchema from "./🧬️schema/📪️exit.json";
import { validateJsonSchemaSubset } from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️fixtures/🔣️.json"), "utf8"));
/** 🗂️ The suite's artifact directory, or the system temporary directory in a bare run. */
const artifactParent = process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();

test("terminates a bounded owned descendant process", async () => {
  const owner = resolve(import.meta.dir, "../🟦️.ts");
  expect(existsSync(owner)).toBe(true);
  if (!existsSync(owner)) return;
  const root = mkdtempSync(resolve(artifactParent, "owned-execution-"));
  const marker = resolve(root, "descendant.txt");
  const source = [
    "const {spawn}=require('node:child_process')",
    "const {writeFileSync}=require('node:fs')",
    "const child=spawn(process.execPath,['-e','setTimeout(() => {}, 10000)'],{stdio:'ignore'})",
    `writeFileSync(${JSON.stringify(marker)},String(child.pid))`,
    "setTimeout(() => {}, 10000)",
  ].join(";");
  const { runOwnedCommand } = await import(owner);
  try {
    await expect(runOwnedCommand(process.execPath, ["-e", source], root, "owned-descendant", 2_000, { stdout: "ignore" })).rejects.toThrow(/timeout process\.execution\.timed-out/);
    const descendant = Number(readFileSync(marker, "utf8"));
    const alive = (): boolean => {
      try {
        process.kill(descendant, 0);
        return true;
      } catch {
        return false;
      }
    };
    for (let attempt = 0; attempt < 40 && alive(); attempt++) await Bun.sleep(25);
    try {
      expect(alive()).toBe(false);
    } finally {
      if (alive()) process.kill(descendant, "SIGKILL");
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}, { timeout: 10_000 });

test("owned command cancellation and UTF-8 reports match independent Node execution", async () => {
  const owner = resolve(import.meta.dir, "../🟦️.ts");
  const root = mkdtempSync(resolve(artifactParent, "owned-reports-")), module = resolve(root, "owner.mjs");
  const { createRequire } = await import("node:module"), { spawnSync } = await import("node:child_process");
  const bundled = await createRequire(import.meta.url)("esbuild").build({entryPoints:[owner],bundle:true,write:false,platform:"node",format:"esm",metafile:true,logLevel:"silent"});
  const neutralValidator="🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts";expect(Object.keys(bundled.metafile.inputs)).toContain(neutralValidator);const neutralOwners=["🧰️framework/🔨️modules/🧬️schema/✅️validator/","🧰️framework/🔨️modules/🧬️schema/📄️source/🔗️closure/","🧰️framework/🔨️modules/🎒️pack/🔤️json/","🧰️framework/🔨️modules/⏳️async/🔔️event-wait/","🧰️framework/🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/","🧰️framework/🔨️modules/⚙️runtime/","🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/","🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/","🧰️framework/📦️packages/🟦️typescript/📁️filesystem/🧾️observation/📁️descriptor/","🧰️framework/📦️packages/🟦️typescript/⚙️runtime/"];expect(Object.keys(bundled.metafile.inputs).every((path:string)=>path.startsWith("🧰️framework/🔨️modules/🏃️process/")||neutralOwners.some(prefix=>path.startsWith(prefix)))).toBe(true);
  writeFileSync(module, bundled.outputFiles[0].text);
  const run = async (api: any, executable: string, row: any): Promise<any> => {
    const marker = resolve(root, row.mode + ".txt"), controller = new AbortController(), lines: string[] = [];
    const source = row.mode === "lines" ? "const b=Buffer.from('first 🧪\\nlast');process.stdout.write(b.subarray(0,8));setTimeout(()=>process.stdout.write(b.subarray(8)),10)" : row.mode === "pre-abort" ? `require('node:fs').writeFileSync(${JSON.stringify(marker)},'spawned')` : row.mode === "abort" ? "console.log('ready');setTimeout(()=>{},10000)" : "process.exit(7)";
    if (row.mode === "pre-abort") controller.abort();
    let error: string | null = null;
    try { await api.runOwnedCommand(executable,["-e",source],root,"owned-vector",fixture.reportExecutionBudgetMs,{signal:controller.signal,onLine:(line:string)=>{lines.push(line);if(row.mode === "abort")controller.abort();}}); }
    catch (failure) { error = String(failure); }
    return {lines,error:row.expectedError === null ? error : error?.includes(row.expectedError) ? row.expectedError : error,created:existsSync(marker)};
  };
  const api = await import(owner);
  for (const row of fixture.cases) {
    const expected = {lines:row.expectedLines,error:row.expectedError,created:false};
    expect(await run(api,process.execPath,row)).toEqual(expected);
    const runner = `const fs=require('node:fs');const root=process.argv[2];const row=JSON.parse(fs.readFileSync(0,'utf8'));const existsSync=fs.existsSync;const resolve=require('node:path').resolve;const fixture=${JSON.stringify({reportExecutionBudgetMs:fixture.reportExecutionBudgetMs})};const run=${run.toString()};import(require('node:url').pathToFileURL(process.argv[1]).href).then(api=>run(api,process.execPath,row)).then(value=>console.log('RESULT '+JSON.stringify(value)));`;
    const independent = spawnSync(registeredToolExecutableV1("node"),["-e",runner,module,root],{input:JSON.stringify(row),encoding:"utf8",timeout:fixture.reportExecutionBudgetMs+5_000});
    writeFileSync(resolve(root, row.mode + ".log"), independent.stdout + independent.stderr);
    expect(independent.status).toBe(0);
    const result = independent.stdout.match(/RESULT (\{[^\n]+\})/u);
    expect(JSON.parse(result![1])).toEqual(expected);
  }
}, 60_000);


test("progress remains observable until explicitly stopped", async () => {
  const { startNativeProgress } = await import("../🟦️.ts");
  const lines: string[] = [], stop = startNativeProgress(fixture.progress.label, fixture.progress.intervalMs, line => lines.push(line));
  await Bun.sleep(fixture.progress.intervalMs * 4); stop();
  expect(lines.some(line => new RegExp(fixture.progress.pattern).test(line))).toBe(true);
  const count=lines.length;await Bun.sleep(fixture.progress.intervalMs*4);expect(lines.length).toBe(count);
});

test("the progress heartbeat is declared in English and German, follows the chosen language and names both when none is chosen, checked against SQLite", async () => {
  const { startNativeProgress } = await import("../🟦️.ts"), database = new Database(":memory:");
  try {
    const cases: [Record<string, string>, string[]][] = [[{ SEMIO_LANGUAGE: "de" }, ["de"]], [{ SEMIO_LANGUAGE: "en", LANG: "de_DE.UTF-8" }, ["en"]], [{ LANG: "de_CH.UTF-8" }, ["de"]], [{ LC_ALL: "C", LANG: "en_US.UTF-8" }, ["en", "de"]], [{ LANGUAGE: "fr:de" }, ["de"]], [{}, ["en", "de"]], [{ LANG: "fr_FR.UTF-8" }, ["en", "de"]]];
    for (const [environment, languages] of cases) {
      const lines: string[] = [], stop = startNativeProgress("x:y $& z", 1, line => lines.push(line), environment);
      await Bun.sleep(40); stop();
      expect(lines.length, JSON.stringify(environment)).toBeGreaterThanOrEqual(languages.length);
      const seen = lines.slice(0, languages.length).map(line => languages.find(language => (database.query("select replace(replace(json_extract(?1,'$.'||?2||'.running'),'{label}',?3),'{seconds}',?4) text").get(JSON.stringify(heartbeatSchema.const.labels), language, "x:y $& z", /(\d+) s$/u.exec(line)?.[1] ?? "") as { text: string }).text === line));
      expect(seen, JSON.stringify(environment)).toEqual(languages);
      for (const line of lines) expect(line).toMatch(/^\[x:y \$& z\] (?:still running after|läuft seit) \d+ s$/u);
      const count = lines.length; await Bun.sleep(20); expect(lines.length).toBe(count);
    }
    expect(heartbeatSchema.const.labels.en.running).not.toContain("elapsedMs");
    expect(heartbeatSchema.const.labels.de.running).not.toContain("elapsedMs");
  } finally { database.close(); }
});

test("the progress heartbeat follows the stdout destination, so stderr routing keeps stdout machine-clean", () => {
  const owner = resolve(import.meta.dir, "../🟦️.ts");
  const script = `import {runOwnedCommand} from ${JSON.stringify(owner)};await runOwnedCommand(process.execPath,["--eval","setTimeout(()=>{},600)"],process.cwd(),"heartbeat",0,{stdout:process.argv[1],progressIntervalMs:50});`;
  for (const mode of ["stderr", "inherit"] as const) {
    const actual = Bun.spawnSync([process.execPath, "--eval", script, mode], { cwd: process.cwd(), env: process.env, stdout: "pipe", stderr: "pipe" });
    expect(actual.exitCode, actual.stderr.toString()).toBe(0);
    const heartbeat = /\[heartbeat\] (?:still running after|läuft seit) \d+ s/u, out = actual.stdout.toString(), err = actual.stderr.toString();
    expect(heartbeat.test(mode === "stderr" ? err : out)).toBe(true);
    expect(heartbeat.test(mode === "stderr" ? out : err)).toBe(false);
  }
});

test("owned timeout and stop drain descendant-created groups and inherited pipes", async () => {
  const { spawn, spawnSync } = await import("node:child_process"), { default: treeKill } = await import("tree-kill");
  const corpus = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️fixtures/🌳️ownership/🔣️.json"), "utf8"));
  const { runOwnedCommand } = await import("../🟦️.ts");
  const root = mkdtempSync(resolve(artifactParent, "owned-groups-"));
  const alive = (pid: number): boolean => {
    try { process.kill(pid, 0); } catch { return false; }
    if (process.platform === "win32") return true;
    const state = spawnSync("ps", ["-o", "stat=", "-p", String(pid)], { encoding: "utf8" });
    return state.status === 0 && !state.stdout.trim().startsWith("Z");
  };
  const source = "const {spawn}=require('node:child_process');const child=spawn(process.execPath,['-e','setInterval(()=>{},10000)'],{detached:process.platform!=='win32',stdio:'inherit'});console.log('READY '+JSON.stringify({root:process.pid,descendant:child.pid}));setInterval(()=>{},10000)";
  const unrelated = spawn(registeredToolExecutableV1("node"), ["-e", "setInterval(()=>{},10000)"], { stdio: "ignore" });
  const unrelatedExited = new Promise<void>(accept => unrelated.once("exit", () => accept()));
  try {
    for (const row of corpus.cases) {
      for (const implementation of ["tree-kill", "owned"] as const) {
        let pids: number[] = [], settled = false, failure = "", oracle: ReturnType<typeof spawn> | undefined, work: Promise<void> | undefined;
        const controller = new AbortController();
        let seen!: () => void; const seenReady = new Promise<void>(accept => { seen = accept; });
        const ready = (line: string): void => {
          if (!line.startsWith("READY ")) return;
          const value = JSON.parse(line.slice(6)); pids = [value.root, value.descendant]; seen();
          if (process.platform !== "win32") {
            const groups = spawnSync("ps", ["-o", "pgid=", "-p", pids.join(",")], { encoding: "utf8" }).stdout.trim().split(/\s+/).map(Number);
            expect(new Set(groups).size).toBe(2);
          }
          if (implementation === "tree-kill") setTimeout(() => treeKill(value.root, "SIGKILL"), row.mode === "timeout" ? row.timeoutMs : 0);
          else if (row.mode === "abort") controller.abort();
          else if (row.mode === "stop") process.emit("SIGTERM");
        };
        try {
          if (implementation === "owned") {
            work = runOwnedCommand("node", ["-e", source], root, "owned-groups", row.timeoutMs, { signal: controller.signal, onLine: ready }).catch(error => { failure = String(error); }).finally(() => { settled = true; });
          } else {
            oracle = spawn(registeredToolExecutableV1("node"), ["-e", source], { detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"] });
            oracle.stdout!.on("data", bytes => String(bytes).trim().split("\n").forEach(ready));
            work = new Promise<void>(accept => oracle!.once("close", () => { settled = true; failure = row.expected.reason; accept(); }));
          }
          await Promise.race([work, Bun.sleep(row.settleMs)]);
          await Promise.race([seenReady, Bun.sleep(row.settleMs)]);
          for (let attempt = 0; attempt < 20 && pids.some(alive); attempt++) await Bun.sleep(25);
          const result = { settled, survivors: pids.filter(alive).length, unrelatedAlive: alive(unrelated.pid!), reason: failure.includes(row.expected.reason) ? row.expected.reason : failure };
          expect(pids.length).toBe(2);
          expect(result).toEqual(row.expected);
        } finally {
          for (const pid of [...pids].reverse()) if (alive(pid)) process.kill(pid, "SIGKILL");
          if (oracle?.exitCode === null && oracle.signalCode === null) oracle.kill("SIGKILL");
          if (work) await Promise.race([work, Bun.sleep(1000)]);
        }
      }
    }
  } finally {
    unrelated.kill("SIGKILL"); await unrelatedExited; rmSync(root, { recursive: true, force: true });
  }
}, 60_000);


test("original owned child close preserves exact status signal and drained output", async () => {
  const corpus=JSON.parse(readFileSync(resolve(import.meta.dir,"🧫️fixtures/📪️exit.json"),"utf8")),rows=corpus.cases;
  expect(new Ajv({strict:true}).compile(exitSchema)(corpus)).toBe(true);
  expect(validateJsonSchemaSubset(exitSchema,corpus)).toEqual([]);
  const {spawnSync}=await import("node:child_process"),{runOwnedCommand}=await import("../🟦️.ts");
  const root=mkdtempSync(resolve(artifactParent,"owned-exit-"));
  const child="const row=JSON.parse(process.argv[1]);process.stdout.write(row.stdout+'\\n');process.stderr.write(row.stderr+'\\n',()=>{if(row.signal)process.kill(process.pid,row.signal);else process.exit(row.code)})";
  const oracle="const{spawn}=require('node:child_process');const row=JSON.parse(process.argv[1]);const child=spawn(process.execPath,['-e',process.argv[2],JSON.stringify(row)],{stdio:['ignore','pipe','pipe']});let stdout='',stderr='';child.stdout.on('data',bytes=>stdout+=bytes);child.stderr.on('data',bytes=>stderr+=bytes);child.once('close',(code,signal)=>console.log(JSON.stringify({code,signal,stdout,stderr})))";
  try {
    for(const row of rows){
      const independent=spawnSync(registeredToolExecutableV1("node"),["-e",oracle,JSON.stringify(row),child],{encoding:"utf8",timeout:10000});expect(independent.status).toBe(0);
      const expected=JSON.parse(independent.stdout),lines:string[]=[];let failure:string|null=null;
      try{await runOwnedCommand("node",["-e",child,JSON.stringify(row)],root,"original-exit",10000,{onLine:line=>lines.push(line)});}catch(error){failure=String(error);}
      expect(lines).toContain(row.stdout);expect(lines).toContain(row.stderr);
      expect(expected.stdout).toBe(row.stdout+"\n");expect(expected.stderr).toBe(row.stderr+"\n");
      if(expected.signal!==null)expect(failure).toContain("was killed by "+expected.signal);
      else if(expected.code!==0)expect(failure).toContain("failed ("+expected.code+")");else expect(failure).toBeNull();
    }
  }finally{rmSync(root,{recursive:true,force:true});}
},30000);
