import { describe, expect, test } from "bun:test";
import captureLimits from "../🧫️fixtures/capture-limits.json" with {type:"json"};
import probeLines from "../🧫️fixtures/probe-lines.json" with {type:"json"};
import registryDocument from "../../🔣️.json" with { type: "json" };
import capacityCases from "../🧫️fixtures/🎟️capacity.json" with { type: "json" };
import toolSchema from "../../🧬️schema/🔣️.json" with { type: "json" };
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { type ToolRunOptionsV1, findToolV1, probeToolAsyncV1, probeToolV1, readToolRegistryV1, resolveToolV1, runToolSyncV1, runToolV1, startToolV1, systemToolHostV1, toolCallerFileV1, ToolErrorV1, toolExitV1, type ToolAdmissionV1, type ToolProgressV1 } from "../../🟦️.ts";

const row = (id: string, command: string, capacity: unknown, callers: string[]) => ({
  id, kind: "runtime", summary: { en: "Probe tool.", de: "Prüfwerkzeug." }, capabilities: ["run"], commands: [command], platforms: ["darwin", "linux", "win32"], pin: { state: "system" },
  provision: { kind: "system", command: "install it" }, locate: [{ kind: "environment", name: "PROBE_" + id.toUpperCase() }], probe: { arguments: ["--version"], pattern: "^([0-9]+\\.[0-9]+\\.[0-9]+)" },
  adapter: "x/adapter.ts", adapterScope: [], allowedCallers: callers, environment: { mode: "inherit", pass: [], deny: ["LEAK_*"], set: { FIXED: "yes" } }, capacity,
});
const document = JSON.parse(JSON.stringify(registryDocument));
document.tools.push(row("heavy", "heavy-tool", { mode: "admit", operation: "command", kind: "build" }, ["only/here/**"]), row("light", "light-tool", { mode: "none" }, ["**"]));
const registry = readToolRegistryV1(document);
const environment = { ...process.env, PROBE_HEAVY: process.execPath, PROBE_LIGHT: process.execPath, LEAK_ME: "1", SEMIO_LANGUAGE: "en" };
const options: ToolRunOptionsV1 = { registry, env: environment, trusted: true, root: process.cwd() };
const failure = (promise: Promise<unknown>): Promise<ToolErrorV1> => promise.then(() => { throw new Error("a failure was expected"); }, error => error as ToolErrorV1);
const program = (source: string) => ["-e", source];

test("command capacity distinguishes format and inspection while retaining admission",async()=>{
 const db=new Database(":memory:");
 const exactRustQuery=`(?1='rustc' and ?3 in ('["--print","sysroot"]','["--print=sysroot"]','["--print","target-libdir"]','["--print=target-libdir"]'))`;
 const validate=new Ajv({strict:true}).compile({$schema:toolSchema.$schema,definitions:toolSchema.definitions,$ref:"#/definitions/CapacityCommandCase"});
 try{
  for(const row of capacityCases.cases){
   expect(validate(row)).toBe(true);
   const input:any=structuredClone(registryDocument);
   const owner=input.tools.find((tool:any)=>tool.commands.includes(row.command))!;
   owner.commands=[row.command,...owner.commands.filter((command:string)=>command!==row.command)];
   owner.locate=[{kind:"script",path:"🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🧫️fixtures/🎟️capacity-probe.mjs",via:"bun"}];
   const selected=readToolRegistryV1(input);
   const oracle=db.query(`with args as(select key,value from json_each(?3)), head as(select key,value from args where key<coalesce((select min(key) from args where value='--'),99999))
      select case
      when ?1='cargo' and (select value from head where substr(value,1,1) not in ('-','+')
        and key not in (select key+1 from head where value in ('-C','-Z','--config','--color')) order by key limit 1) in ('update','generate-lockfile')
        and (exists(select 1 from head where value='--frozen')
          or exists(select 1 from head where value='--locked') and exists(select 1 from head where value='--offline')) then 'tool-query'
      when ?1 in ('gofmt','rustfmt') or (?1='go' and ?2='fmt') then 'tool-format'
      when (?1='go' and ?2 in ('version','env')) or (?1 in ('cargo','rustc') and ?2 in ('--version','-V','-vV')) or (?1='cargo' and ?2 in ('metadata','locate-project','pkgid')) then 'tool-query'
      when ${exactRustQuery} then 'tool-query'
      when ?1 in ('cargo','rustc') then 'cargo'
      else 'command' end operation`).get(row.command,row.arguments[0]??"",JSON.stringify(row.arguments))as{operation:string};
   expect(oracle.operation).toBe(row.operation);
   const exempt=db.query(`select ((?1 in ('cargo','rustc') and ?2 in ('--version','-V','-vV')) or (?1='cargo' and ?2 in ('metadata','locate-project','pkgid')) or ${exactRustQuery}) as exempt`).get(row.command,row.arguments[0]??"",JSON.stringify(row.arguments))as{exempt:number};
   expect(exempt.exempt===1,"the registry marks exactly the compiler identity and workspace description queries light-exempt").toBe(row.lightExempt===true);
   let admissions=0;
   const admission:ToolAdmissionV1=async(ask,body)=>{
    admissions++;
    expect(ask.operation).toBe(row.operation);
    expect<unknown>(ask.kind).toBe(row.kind);
    return body({environment:{},jobs:1});
   };
   const result=await runToolV1(owner.id,row.arguments,{registry:selected,command:row.command,trusted:true,root:process.cwd(),env:environment,capture:true,heavy:false,admission});
   expect(result.status).toBe(0);
   expect(JSON.parse(result.stdout)).toEqual(row.arguments);
   expect(admissions,"a light read-only query takes no admission, every other run takes one").toBe(row.lightExempt===true?0:1);
   if(row.lightExempt===true){
    const heavy=await runToolV1(owner.id,row.arguments,{registry:selected,command:row.command,trusted:true,root:process.cwd(),env:environment,capture:true,heavy:true,admission});
    expect(heavy.status).toBe(0);
    expect(admissions,"a heavy run of the same query is admitted as declared").toBe(1);
   }
  }
 }finally{db.close();}
});

describe("runToolV1", () => {
  test("compares complete and first-line compiler probes independently",async()=>{
    const raw=structuredClone(document),tool=raw.tools.find((entry:{id:string})=>entry.id==="light");
    tool.probe.arguments=program("process.stdout.write("+JSON.stringify(probeLines.output)+")");
    const scoped=readToolRegistryV1(raw),oracle=new Database(":memory:");
    try{
      for(const row of probeLines.cases){
        const independent=oracle.query("select (case when ?1 then rtrim(substr(?2,1,instr(?2,char(10))-1),char(13)) else rtrim(?2,char(13)||char(10)) end)=?3 as matches").get(row.first?1:0,probeLines.output,row.expected)as{matches:number};
        expect(independent.matches===1).toBe(row.accepted);
        const result=runToolV1("light",program("process.stdout.write('accepted')"),{...options,registry:scoped,capture:true,expectedProbe:row.expected,firstProbeLine:row.first});
        if(row.accepted)expect(await result).toMatchObject({status:0,stdout:"accepted"});
        else await expect(result).rejects.toMatchObject({code:"failed"});
      }
    }finally{oracle.close();}
  });
  test("captures output under the sanitized environment of the registry", async () => {
    const result = await runToolV1("heavy", program("console.log(process.env.FIXED, process.env.SEMIO_TOOL_RUN, process.env.LEAK_ME)"), { ...options, capture: true, admission: false });
    expect(result.stdout.trim()).toBe("yes heavy undefined");
    expect(result.status).toBe(0);
    expect(result.resolution.source).toBe("environment");
  });
  test("captured streams each enforce a complete byte boundary", async () => {
    const oracle = new Database(":memory:");
    try {
      for (const row of captureLimits) {
        const bytes = oracle.query("SELECT max(length(cast(?1 as blob)),length(cast(?2 as blob))) AS size").get(row.stdout,row.stderr) as {size:number};
        expect(bytes.size <= row.limit).toBe(row.accepted);
        const args = program(`process.stdout.write(${JSON.stringify(row.stdout)});process.stderr.write(${JSON.stringify(row.stderr)})`);
        const result = runToolV1("light", args, {...options, capture:true, check:false, maxBuffer:row.limit});
        if (row.accepted) expect(await result).toMatchObject({status:0, stdout:row.stdout, stderr:row.stderr});
        else await expect(result).rejects.toMatchObject({code:"output-limit"});
      }
    } finally {oracle.close();}
  });
  test("throws on a failure by default and reports it with check false", async () => {
    await expect(runToolV1("light", program("process.exit(3)"), { ...options, capture: true })).rejects.toMatchObject({ code: "failed", status: 3 });
    expect((await runToolV1("light", program("process.exit(3)"), { ...options, capture: true, check: false })).status).toBe(3);
    expect((await runToolV1("light", program("process.exit(4)"), { ...options, check: false, stdout: "ignore" })).status).toBe(4);
  });
  test("streams lines of a tool to the caller", async () => {
    const lines: string[] = [];
    await runToolV1("light", program("console.error('from the tool')"), { ...options, stdout: "ignore", onLine: (line, stream) => lines.push(`${stream}:${line}`) });
    expect(lines).toEqual(["stderr:from the tool"]);
  });
  test("refuses an unknown tool and a caller the registry does not allow, in the chosen language", async () => {
    await expect(runToolV1("nope", [], options)).rejects.toMatchObject({ code: "unknown-tool" });
    const refused = await failure(runToolV1("heavy", [], { ...options, trusted: false, caller: "other/place.ts", admission: false }));
    expect(refused).toMatchObject({ code: "caller-refused" });
    expect(refused.message).toContain("other/place.ts may not run heavy");
    const german = await failure(runToolV1("heavy", [], { ...options, trusted: false, caller: "other/place.ts", env: { ...environment, SEMIO_LANGUAGE: "de" } }));
    expect(german.message).toContain("darf heavy nicht ausführen");
    await expect(runToolV1("heavy", program("0"), { ...options, trusted: false, caller: "only/here/a.ts", capture: true, admission: false })).resolves.toMatchObject({ status: 0 });
    await expect(runToolV1("heavy", program("0"), { ...options, trusted: false, caller: "other/place.ts", env: { ...environment, SEMIO_TOOL_GUARD: "off" }, capture: true, admission: false })).resolves.toMatchObject({ status: 0 });
  });
  test("names the provisioning command when a tool is missing", async () => {
    const missing = await failure(runToolV1("light", [], { ...options, env: { SEMIO_LANGUAGE: "de" } }));
    expect(missing).toMatchObject({ code: "tool-missing" });
    expect(missing.message).toContain("nicht gefunden");
    expect(missing.message).toContain("install it");
  });
  test("cancels a running tool and its process tree", async () => {
    for (const capture of [true, false]) {
      const controller = new AbortController(), started = performance.now();
      setTimeout(() => controller.abort(), 150);
      await expect(runToolV1("light", program("setTimeout(() => {}, 30000)"), { ...options, capture, signal: controller.signal, stdout: "ignore" })).rejects.toMatchObject({ code: "cancelled" });
      expect(performance.now() - started).toBeLessThan(10000);
    }
  });
  test("ends a captured run at its deadline", async () => {
    const result = await runToolV1("light", program("setTimeout(() => {}, 30000)"), { ...options, capture: true, timeout: 200, check: false });
    expect(result.status).toBeNull();
    expect(result.signal).not.toBeNull();
  });
  test("waits for machine capacity before a heavy tool starts and runs it with the grant", async () => {
    const asks: string[] = [], events: ToolProgressV1["phase"][] = [];
    const admission: ToolAdmissionV1 = async (ask, body) => { asks.push(`${ask.tool}:${ask.operation}:${ask.kind}`); return body({ environment: { SEMIO_GRANT: "granted" }, jobs: 2 }); };
    const result = await runToolV1("heavy", program("console.log(process.env.SEMIO_GRANT)"), { ...options, capture: true, admission, onProgress: event => events.push(event.phase) });
    expect(result.stdout.trim()).toBe("granted");
    expect(asks).toEqual(["heavy:command:build"]);
    expect(events).toEqual(["admitting", "running", "finished"]);
    await runToolV1("light", program("0"), { ...options, capture: true, admission });
    expect(asks.length).toBe(1);
  });
  test("passes a cancellation that arrives while waiting for capacity to the gate", async () => {
    const controller = new AbortController();
    const admission: ToolAdmissionV1 = (_ask, _body, signal) => new Promise((_, reject) => signal!.addEventListener("abort", () => reject(new ToolErrorV1("cancelled", "heavy", "waiting cancelled"))));
    setTimeout(() => controller.abort(), 50);
    await expect(runToolV1("heavy", program("0"), { ...options, capture: true, admission, signal: controller.signal })).rejects.toMatchObject({ code: "cancelled" });
  });
});

describe("runToolSyncV1 and startToolV1", () => {
  test("run a tool to completion with Node's option names and result shapes", () => {
    const text = runToolSyncV1("light", program("console.log('sync')"), { ...options, encoding: "utf8" });
    expect(text.stdout.trim()).toBe("sync");
    expect(Buffer.isBuffer(runToolSyncV1("light", program("console.log('sync')"), options).stdout)).toBe(true);
    expect(runToolSyncV1("heavy", program("console.log('heavy')"), { ...options, encoding: "utf8" }).stdout.trim()).toBe("heavy");
    expect(runToolSyncV1("light", program("process.exit(2)"), options).status).toBe(2);
    expect(() => runToolSyncV1("light", program("process.exit(2)"), { ...options, check: true })).toThrow("light failed");
    const stalled = runToolSyncV1("light", program("setTimeout(() => {}, 30000)"), { ...options, timeout: 200 });
    expect(stalled.status).toBeNull();
    expect(stalled.error).toBeDefined();
  });
  test("start a tool and answer its process", async () => {
    const child = startToolV1("light", program("console.log(process.env.FIXED)"), { ...options, stdio: ["ignore", "pipe", "inherit"] });
    let out = "";
    child.stdout!.on("data", bytes => { out += bytes; });
    expect(await toolExitV1(child)).toBe(0);
    expect(out.trim()).toBe("yes");
    expect(await toolExitV1(startToolV1("light", program("process.exit(5)"), options))).toBe(5);
  });
});

describe("caller and probe", () => {
  test("accepts the declared caller as a path, a file URL or an absolute path", async () => {
    const allowed: ToolRunOptionsV1 = { ...options, trusted: false, capture: true, admission: false };
    for (const caller of ["only/here/a.ts", "file://" + process.cwd() + "/only/here/a.ts", process.cwd() + "/only/here/a.ts"]) await expect(runToolV1("heavy", program("0"), { ...allowed, caller })).resolves.toMatchObject({ status: 0 });
    await expect(runToolV1("heavy", program("0"), { ...allowed, caller: process.cwd() + "/elsewhere/a.ts" })).rejects.toMatchObject({ code: "caller-refused" });
    await expect(runToolV1("heavy", program("0"), { ...allowed, caller: "elsewhere/a.ts", env: { ...environment, SEMIO_TOOL_GUARD: "warn" } })).resolves.toMatchObject({ status: 0 });
  });
  test("finds the first stack frame outside the tools module relative to the root", () => {
    const stack = ["Error", "    at runToolV1 (/r/🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts:1:1)", "    at job (file:///r/a/b%20c.ts:3:4)", "    at x (/other/z.ts:1:1)"].join("\n");
    expect(toolCallerFileV1("/r", stack)).toBe("a/b c.ts");
    expect(toolCallerFileV1("/elsewhere", "    at f (/r/a.ts:1:1)")).toBeUndefined();
    expect(toolCallerFileV1("/r", "")).toBeUndefined();
  });
  test("asks a resolved tool for its version", () => {
    const entry = findToolV1("light", registry)!, resolution = resolveToolV1(entry, systemToolHostV1(process.cwd(), environment), registry);
    expect(probeToolV1(entry, resolution, environment)).toBe(Bun.version);
  });
  test("asks a resolved tool for its version without blocking and gets the same answer", async () => {
    const entry = findToolV1("light", registry)!, resolution = resolveToolV1(entry, systemToolHostV1(process.cwd(), environment), registry);
    expect(await probeToolAsyncV1(entry, resolution, environment)).toBe(probeToolV1(entry, resolution, environment));
    expect(await probeToolAsyncV1(entry, { ...resolution, command: null }, environment)).toBeNull();
    const stopped = new AbortController(); stopped.abort();
    expect(await probeToolAsyncV1(entry, resolution, environment, process.cwd(), stopped.signal)).toBeNull();
  });
});

test("rustup delegates compiler capacity and clamps only Cargo's own arguments", async () => {
  const cases = (await import("../🧫️fixtures/rustup-capacity.json")).default;
  const input = structuredClone(registryDocument);
  const rustup = input.tools.find(tool => tool.id === "rustup")!;
  Object.assign(rustup, {locate: [{kind:"script", path:"🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🧫️fixtures/🎟️capacity-probe.mjs", via:"bun"}]});
  for (const item of cases) {
    const admissions: string[] = [];
    const admission: ToolAdmissionV1 = async (ask, execute) => {
      admissions.push(ask.tool);
      expect<unknown>(ask.operation).toBe(item.operation);
      return execute({jobs:1, environment:{}});
    };
    const result = await runToolV1("rustup", item.args, {...options, registry:readToolRegistryV1(input), trusted:true, heavy:false, capture:true, admission});
    expect(admissions).toEqual(item.tool ? [item.tool] : []);
    expect(JSON.parse(result.stdout)).toEqual(item.output);
  }
});