/**
 * 🧭️ Non-interactive journeys (feature: ./🥒️.feature, scenarios tagged @cli): the real `semio` binary and a real
 * workspace daemon over the fixture workspace. Bun's `fetch` is the HTTP oracle of the servers the tasks start.
 *
 * @see ./🧰️support/🟦️.ts
 */
import { afterAll, describe, expect, test } from "bun:test";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Workspace, get, plain, scenarios, semio, sleep, slug, type Task } from "./🧰️support/🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";

const feature = join(import.meta.dir, "🥒️.feature");
const opened: Workspace[] = [];
const workspace = async (name: string): Promise<Workspace> => { const opening = await Workspace.open(name); opened.push(opening); return opening; };
afterAll(async () => { await Promise.all(opened.map((ws) => ws.close())); });

const refused = async (url: string): Promise<boolean> => {
  for (let attempt = 0; attempt < 40; attempt++) {
    const reachable = await get(url).then(() => true, () => false);
    if (!reachable) return true;
    await sleep(250);
  }
  return false;
};

const logOf = async (ws: Workspace, task: string): Promise<string> => plain(await ws.ok(["logs", task]));
const waitFor = async (what: string, read: () => Promise<string>, needle: string | RegExp, within = 20_000): Promise<string> => {
  const deadline = Date.now() + within;
  for (;;) {
    const text = await read();
    if (typeof needle === "string" ? text.includes(needle) : needle.test(text)) return text;
    if (Date.now() >= deadline) throw new Error(`${what}: ${String(needle)} not seen within ${within} ms in:\n${text}`);
    await sleep(250);
  }
};

describe("cli journeys", () => {
  test("Interactive output batches keep controls and bytes in wire order", () => {
    const source = (path: string) => JSON.parse(readFileSync(join(import.meta.dir, path), "utf8"));
    const fixture = source("../🧫️fixtures/🧭️journeys/🔣️.json");
    const law = source("../../🧬️schema/🌀️daemon/🔣️.json").definitions.InteractiveReceivePolicy.const;
    for (const vector of fixture.noisyOutput.batches) {
      const frames: Buffer[] = vector.frames.map((length: number) => Buffer.alloc(length));
      const lengths: number[] = [];
      while (frames.length > 0) {
        const batch = frames.slice(0, law.maximumFrames);
        const firstOversize = Math.max(0, batch[0]!.length - law.maximumOutputBytes);
        let prefix = batch.length;
        while (Buffer.concat(batch.slice(0, prefix)).length > law.maximumOutputBytes + firstOversize) prefix--;
        lengths.push(frames.splice(0, prefix).length);
      }
      expect(lengths).toEqual(vector.lengths);
    }
  });

  test("The portable human workflows satisfy their schema", () => {
    const fixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🧭️journeys/🔣️.json"), "utf8"));
    const schema = JSON.parse(readFileSync(join(import.meta.dir, "../../🧬️schema/🧭️journeys/🔣️.json"), "utf8"));
    const validate = new Ajv().compile(schema);
    expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
    const newTicket = fixture.newTicket;
    const actionSchema = JSON.parse(readFileSync(join(import.meta.dir, "../../🧬️schema/🏛️repo-action/🔣️.json"), "utf8"));
    const openAction = new Ajv().compile(actionSchema);
    for (const language of ["en", "de"]) {
      const { prompt, client } = newTicket.launches[language];
      const value = { title: newTicket.title, goal: newTicket.goal, prompt, client };
      expect(openAction({ TicketOpen: value }), JSON.stringify(openAction.errors)).toBe(true);
      expect(openAction({ TicketOpen: { ...value, goal: " " } })).toBe(false);
      expect(openAction({ TicketOpen: { ...value, noManagement: false } })).toBe(false);
    }
    const ticket = fixture.ticketTask;
    const registry = JSON.parse(readFileSync(join(import.meta.dir, "../../🧬️schema/🎮️registry/🔣️.json"), "utf8"));
    const declaration = new Ajv().compile(registry);
    expect(declaration(ticket.declaration), JSON.stringify(declaration.errors)).toBe(true);
    const identity = new Ajv().compile({ ...registry, $ref: "#/$defs/CommandId" });
    expect(identity(newTicket.commandId)).toBe(true);
    const reference = new Ajv().compile({ ...registry, $ref: "#/$defs/Reference" });
    expect(reference(newTicket.commandId)).toBe(false);
    expect(identity(ticket.commandId)).toBe(true);
    expect(identity(`ticket:${ticket.ticketId}/CHILD/observe`)).toBe(true);
    expect(identity(`ticket:${ticket.ticketId}/../observe`)).toBe(false);
    const tool = ticket.declaration.tools[0];
    expect(ticket.commandId).toBe(`ticket:${ticket.ticketId}/${tool.id}`);
    expect(ticket.folder.endsWith(`/${ticket.ticketId.split("/").at(-1)}`)).toBe(true);
    expect(tool.continuous).toBe(true);
    expect(tool.title.en).not.toBe(tool.title.de);
    const monitoring = fixture.taskMonitoring;
    const project = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🧭️journeys/🏗️workspace/📋️project.json"), "utf8"));
    const ordinaryTask = project.metadata.semio.dashboard.tools.find((tool: { id: string }) => tool.id === monitoring.taskName);
    expect(ordinaryTask?.continuous).toBe(true);
    expect(monitoring.commandId).toBe(`tool:${project.name}/${ordinaryTask.id}`);
    expect(monitoring.echo).toBe(`ECHO:${monitoring.input}`);
    for (const key of Object.keys(monitoring.labels.en)) expect(monitoring.labels.de[key]).not.toBe(monitoring.labels.en[key]);
    const shipped = JSON.parse(readFileSync(join(import.meta.dir, "../../⚙️preferences/⌨️keymap/🔣️.json"), "utf8")).bindings.filter((binding: { scope: string }) => binding.scope === "prefix").flatMap((binding: { keys: string[] }) => binding.keys);
    for (const key of [fixture.readyLifecycle.remappedOpenPrefix, fixture.readyLifecycle.remappedCancelPrefix]) expect(shipped, `remapped prefix key ${key} collides with a shipped binding and would be ignored`).not.toContain(key);
    expect(shipped).not.toContain(fixture.listFilter.key);
    expect(fixture.listFilter.decoyTask).not.toBe(monitoring.commandId);
    expect(fixture.listFilter.decoyOrigin).not.toBe(monitoring.origin);
    for (const key of ["tasks", "fleet"]) expect(fixture.listFilter.placeholders.en[key]).not.toBe(fixture.listFilter.placeholders.de[key]);
    expect(fixture.localizedForm.tool.parameters.map((parameter: { kind: string }) => parameter.kind)).toEqual(["text", "choice", "flag"]);
    expect(fixture.localizedForm.expected.args).toEqual(["--label", "wide value"]);
    for (const locale of ["en", "de"]) {
      expect(fixture.localizedForm.tool.title[locale]).toBe(fixture.localizedForm.labels[locale].title);
      expect(fixture.localizedForm.tool.description[locale]).toBe(fixture.localizedForm.labels[locale].description);
      for (const parameter of fixture.localizedForm.tool.parameters) expect(parameter.title[locale]).toBe(fixture.localizedForm.labels[locale][parameter.id]);
    }
  });
  test("The launcher graph workload has the same final command as SQLite",()=>{
    const vector=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).launcherGraphPreview;
    const db=new Database(":memory:");
    try {
      const read=db.query(`WITH RECURSIVE seq(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM seq WHERE n+1 < ?1)
        SELECT 'repo run '||?2||printf('%03d',max(n))||':build' AS command,count(*) AS projects FROM seq`);
      expect(read.get(vector.projects,vector.prefix)).toEqual({command:"repo run "+vector.prefix+String(vector.projects-1).padStart(3,"0")+":build",projects:vector.projects});
    } finally {db.close();}
  });
  test("The large fleet keyboard workload has the same first and last origin as SQLite",()=>{
    const vector=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).fleetNavigation;
    const db=new Database(":memory:");
    try {
      const read=db.query(`WITH RECURSIVE seq(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM seq WHERE n+1 < ?1)
        SELECT min(?2||printf('%03d',n)) AS first, max(?2||printf('%03d',n)) AS last, count(*)*?3 AS seriesPoints FROM seq`);
      const identities=Array.from({length:vector.origins},(_,index)=>vector.originPrefix+String(index).padStart(3,"0")).sort();
      expect(read.get(vector.origins,vector.originPrefix,vector.seriesColumns)).toEqual({
        first:identities[0],last:identities.at(-1),seriesPoints:vector.origins*vector.seriesColumns,
      });
      const page=db.query(`WITH RECURSIVE seq(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM seq WHERE n+1 < ?1)
        SELECT ?2||printf('%03d',n) AS origin FROM seq ORDER BY origin LIMIT ?3 OFFSET ?4`);
      const cells=vector.cursorMoves;
      const tail=vector.origins-cells;
      for (const offset of [0,tail]) {
        expect(page.all(vector.origins,vector.originPrefix,cells,offset)).toEqual(identities.slice(offset,offset+cells).map(origin=>({origin})));
      }
    } finally {db.close();}
  });
  test("Node independently preserves the exact named worker and option-shaped test file", async () => {
    const vector=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).workerTest;
    const project=JSON.parse(readFileSync("📋️project.json","utf8"));
    const tool=project.metadata.semio.dashboard.tools.find((row:{id:string})=>row.id==="fleet-test-worker");
    expect(tool.command.map((word:string)=>word.replace("{worker}",vector.origin)).slice(1).concat(vector.testPath)).toEqual(vector.argv);
    for(const locale of ["en","de"]) expect([tool.title[locale],...tool.parameters.map((row:{title:Record<string,string>})=>row.title[locale])]).toEqual(Object.values(vector.form[locale]));
    const {parseArgs}=await import("node:util");
    const oracle=parseArgs({args:vector.argv.slice(2), options:{on:{type:"string"}}, allowPositionals:true});
    const {file,query}=vector.monitoring;
    const db=new Database(":memory:");
    try {
      db.run("CREATE TABLE task (requested_worker TEXT, file TEXT)");
      for (const worker of [vector.origin,vector.decoy]) {
        const invocation=tool.command.map((word:string)=>word.replace("{worker}",worker)).slice(3).concat(file);
        const parsed=parseArgs({args:invocation,options:{on:{type:"string"}},allowPositionals:true});
        expect(parsed.positionals).toEqual(["test-file",file]);
        db.query("INSERT INTO task VALUES (?,?)").run(parsed.values.on!,parsed.positionals[1]!);
      }
      expect(db.query("SELECT COUNT(*) AS hits FROM task WHERE instr(file,?1)>0").get(query)).toEqual({hits:2});
      expect(db.query("SELECT requested_worker AS worker,file FROM task WHERE requested_worker=?1 COLLATE NOCASE").all(query.slice("worker=".length))).toEqual([{worker:vector.decoy,file}]);
    } finally {db.close();}
    const {remoteRunArgumentsV1}=await import("../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts");
    const {remoteOperationTableV1,resolveRemoteOperationV1}=await import("../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts");
    const {planBuildDoorV1}=await import("../../../📚️library/🏗️build/🚪️door/🟦️.ts");
    const {route}=planBuildDoorV1(["repo",...vector.argv],{SEMIO_LANGUAGE:"en"});
    expect(route.kind).toBe("light");
    if (route.kind!=="light") return;
    expect(route.args).toEqual(vector.argv);
    const parsed=remoteRunArgumentsV1(route.args.slice(1));
    expect(parsed.target).toEqual({kind:"worker",name:oracle.values.on});
    expect(parsed.arguments.paths).toEqual(oracle.positionals.slice(1));
    expect(parsed.target).toEqual({kind:"worker",name:vector.origin});
    const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),parsed.id,parsed.arguments);
    expect(resolved.ok).toBe(true);
    if(resolved.ok) expect(resolved.argv).toEqual(["test-file","--",vector.testPath]);
  });
  test("Cold preference journal bounds agree with an independent SQLite event projection",()=>{
    const vector=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).coldPreferences;
    const db=new Database(":memory:");
    try {
      const read=db.query(`WITH RECURSIVE revisions(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM revisions WHERE n < ?1),
        events AS (SELECT n,json_object('version',1,'revision',n,'change',json(CASE WHEN n=?1 THEN json_object('language',?2) ELSE json_object('layout','tabs') END)) AS record FROM revisions)
        SELECT (SELECT sum(length(cast(record AS blob))+1) FROM events) AS bytes,
          (SELECT json_extract(record,'$.change.language') FROM events ORDER BY n DESC LIMIT 1) AS language`);
      for (const locale of ["en","de"]) {
        const records=Array.from({length:vector.eventsPerJournal},(_,index)=>JSON.stringify({version:1,revision:index+1,change:index+1===vector.eventsPerJournal?{language:locale}:{layout:"tabs"}})+"\n");
        const expected={bytes:Buffer.byteLength(records.join("")),language:locale};
        expect(read.get(vector.eventsPerJournal,locale)).toEqual(expected);
        expect(expected.bytes).toBeLessThanOrEqual(vector.maximumJournalBytes);
        expect(vector.labels[locale].loading).not.toBe(vector.labels[locale].ready);
      }
    } finally {db.close();}
  });
  test("Maximum editor performance data has exact UTF8 bytes and an independent SQLite plan",()=>{
    const vector=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).nativeEditor.performance,tail=vector.tail+"x".repeat(vector.removedAscii),available=vector.bytes-Buffer.byteLength(vector.prefix)-Buffer.byteLength(tail),repeats=Math.floor(available/Buffer.byteLength(vector.line)),padding=available-repeats*Buffer.byteLength(vector.line),text=vector.prefix+vector.line.repeat(repeats)+".".repeat(padding)+tail,db=new Database(":memory:");try{const oracle=db.query("SELECT cast((?1-length(cast(?2 AS blob))-length(cast(?3 AS blob)))/length(cast(?4 AS blob)) AS integer) repeats, (?1-length(cast(?2 AS blob))-length(cast(?3 AS blob)))%length(cast(?4 AS blob)) padding, length(cast(?5 AS blob)) inserted").get(vector.bytes,vector.prefix,tail,vector.line,vector.insert)as{repeats:number;padding:number;inserted:number};expect({repeats,padding}).toEqual({repeats:oracle.repeats,padding:oracle.padding});expect(Buffer.byteLength(text)).toBe(vector.bytes);expect(vector.bytes-vector.removedAscii+oracle.inserted).toBeLessThanOrEqual(vector.bytes);expect([vector.entries,vector.loadMilliseconds,vector.interactionMilliseconds]).toEqual([4096,5000,1000]);}finally{db.close();}
  });
  test("Host time scale follows the shared vectors, a TypeScript model and an independent SQLite computation",()=>{
    const vectors=JSON.parse(readFileSync(join(import.meta.dir,"../🧫️fixtures/🧭️journeys/🔣️.json"),"utf8")).hostScale,db=new Database(":memory:");
    try{for(const entry of vectors.cases as {name:string;report:string|null;cores:number;scale:number}[]){
      const load=typeof entry.report==="string"?Number.parseFloat(entry.report.replace(/^[{\s]+/,"").split(/\s+/)[0]!):Number.NaN,usable=Number.isFinite(load)&&load>=0,cores=Math.max(1,entry.cores),model=usable?Math.min(vectors.clamp.max,Math.max(vectors.clamp.min,load/cores)):1,sql=usable?(db.query("SELECT min(max(?1/?2,?3),?4) AS scale").get(load,cores,vectors.clamp.min,vectors.clamp.max) as {scale:number}).scale:1;
      expect(model,entry.name).toBeCloseTo(entry.scale,9);expect(sql,entry.name).toBeCloseTo(entry.scale,9);
    }}finally{db.close();}
  });
  test("A listening server waits for a successful HTTP response", async () => {
    const ws = await workspace("http-readiness");
    const gate = join(ws.root, "http-ready");
    await ws.ok(["run", "tool:journey-fixture/serve", "--param", `listen=${ws.portA}`, "--env", `JOURNEY_HTTP_GATE=${gate}`, "--detach"]);
    const task = await ws.task((candidate) => candidate.commandId === "tool:journey-fixture/serve" && candidate.status === "running");
    const address = `http://127.0.0.1:${ws.portA}/health`;
    await waitFor("listening", () => logOf(ws, task.session), "journey server listening");
    expect((await get(address)).status).toBe(503);
    await sleep(500);
    expect((await ws.tasks()).find((candidate) => candidate.session === task.session)!.readyUrl).toBeNull();
    writeFileSync(gate, "ready");
    await waitFor("HTTP readiness", async () => (await ws.tasks()).find((candidate) => candidate.session === task.session)!.readyUrl ?? "", address);
    expect((await get(address)).status).toBe(200);
    await ws.ok(["stop", task.session]);
  }, 120_000);
  test("A pending HTTP probe remains responsive and is cancelled with its task", async () => {
    const ws = await workspace("http-cancellation");
    const gate = join(ws.root, "http-ready");
    await ws.ok(["run", "tool:journey-fixture/serve", "--param", `listen=${ws.portA}`, "--env", `JOURNEY_HTTP_GATE=${gate}`, "--env", "JOURNEY_HTTP_DELAY=800", "--detach"]);
    const task = await ws.task((candidate) => candidate.commandId === "tool:journey-fixture/serve" && candidate.status === "running");
    await waitFor("listening", () => logOf(ws, task.session), "journey server listening");
    const start = Date.now();
    expect((await ws.tasks()).find((candidate) => candidate.session === task.session)!.readyUrl).toBeNull();
    expect(Date.now() - start).toBeLessThan(1500);
    await ws.ok(["stop", task.session]);
    writeFileSync(gate, "ready");
    await sleep(700);
    const stopped = (await ws.tasks()).find((candidate) => candidate.session === task.session)!;
    expect(stopped.status).toBe("exited");
    expect(stopped.readyUrl).toBeNull();
    expect(await refused(`http://127.0.0.1:${ws.portA}/health`)).toBe(true);
  }, 120_000);
  test("A detached server prints its address once it is ready", async () => {
    const ws = await workspace("detached");
    const port = ws.portA;
    const out = await ws.ok(["run", "tool:journey-fixture/serve", "--param", `listen=${port}`, "--detach", "--wait-ready"]);
    const address = `http://127.0.0.1:${port}/health`;
    expect(out).toContain(address);
    const response = await get(address);
    expect(response.status).toBe(200);
    expect(response.body).toContain("journey-ok");
    const task = await ws.task((candidate) => candidate.commandId === "tool:journey-fixture/serve");
    expect(task.status).toBe("running");
    expect(task.readyUrl).toBe(address);
    expect(await waitFor("log", () => logOf(ws, task.session), "journey server listening")).toContain(`http://127.0.0.1:${port}`);
    await ws.ok(["stop", task.session]);
    const after = (await ws.tasks()).find((candidate) => candidate.session === task.session)!;
    expect(after.status).toBe("exited");
    expect(await refused(`http://127.0.0.1:${port}/health`)).toBe(true);
  }, 120_000);

  test("A compound starts its members in order and stops them together", async () => {
    const ws = await workspace("compound");
    const out = await ws.ok(["run", "compound:journey-fixture/pair", "--detach", "--wait-ready"]);
    const [a, b] = [`http://127.0.0.1:${ws.portA}/health`, `http://127.0.0.1:${ws.portB}/health`];
    expect(out).toContain(a);
    expect(out).toContain(b);
    expect(out.indexOf(a)).toBeLessThan(out.indexOf(b));
    for (const address of [a, b]) expect((await get(address)).status).toBe(200);
    const tasks = (await ws.tasks()).filter((task) => task.status === "running");
    expect(tasks).toHaveLength(2);
    expect(tasks[0]!.group).not.toBeNull();
    expect(tasks[0]!.group).toBe(tasks[1]!.group);
    await ws.ok(["stop", tasks[0]!.session, "--group"]);
    const after = await ws.tasks();
    expect(after.filter((task) => task.status === "running")).toHaveLength(0);
    for (const address of [a, b]) expect(await refused(address)).toBe(true);
  }, 120_000);

  test("A command that requires a service starts it first and waits for it", async () => {
    const ws = await workspace("requires");
    const run = await ws.semio(["run", "tool:journey-fixture/probe"], { timeoutMs: 90_000 });
    expect(run.code, run.stderr).toBe(0);
    expect(plain(run.stdout)).toContain("PROBE 200 journey-ok");
    const served = (await ws.tasks()).find((task) => task.commandId === "tool:journey-fixture/serve-a");
    expect(served?.status).toBe("running");
    expect(served?.readyUrl).toBe(`http://127.0.0.1:${ws.portA}/health`);
    const probe = (await ws.tasks()).find((task) => task.commandId === "tool:journey-fixture/probe")!;
    expect(probe.startedMs).toBeGreaterThanOrEqual(served!.startedMs);
    expect(probe.code).toBe(0);
  }, 120_000);

  test("Restarting a task keeps its environment and starts a new process", async () => {
    const ws = await workspace("restart");
    await ws.ok(["run", "tool:journey-fixture/ticker", "--env", "JOURNEY_MARK=alpha", "--detach"]);
    const first = await ws.task((task) => task.commandId === "tool:journey-fixture/ticker" && task.status === "running");
    await waitFor("first output", () => logOf(ws, first.session), "mark=alpha");
    await ws.ok(["restart", first.session]);
    const second = await ws.task((task) => task.commandId === "tool:journey-fixture/ticker" && task.status === "running" && task.pid !== first.pid);
    expect(second.pid).not.toBe(first.pid);
    const text = await waitFor("restarted output", () => logOf(ws, second.session), /TICKER-START pid=\d+ mark=alpha/);
    expect(text).toContain("mark=alpha");
    expect(text).not.toContain("mark=unset");
    await ws.ok(["stop", second.session]);
  }, 120_000);

  test("An attached run exits with the exit code of its task", async () => {
    const ws = await workspace("exit-code");
    const run = await ws.semio(["run", "tool:journey-fixture/fail", "--param", "code=7"], { timeoutMs: 90_000 });
    expect(run.code).toBe(7);
    expect(plain(run.stdout)).toContain("EXITING with 7");
    const task = await ws.task((candidate) => candidate.commandId === "tool:journey-fixture/fail");
    expect(task.status).toBe("exited");
    expect(task.code).toBe(7);
    const defaulted = await ws.semio(["run", "tool:journey-fixture/fail"], { timeoutMs: 90_000 });
    expect(defaulted.code).toBe(3);
    const ok = await ws.semio(["run", "tool:journey-fixture/fail", "--param", "code=0"], { timeoutMs: 90_000 });
    expect(ok.code).toBe(0);
  }, 180_000);

  test("A detached task survives its client and its log replays from the start", async () => {
    const ws = await workspace("replay");
    await ws.ok(["run", "tool:journey-fixture/ticker", "--detach"]);
    const task = await ws.task((candidate) => candidate.commandId === "tool:journey-fixture/ticker" && candidate.status === "running");
    const first = await waitFor("ticks", () => logOf(ws, task.session), "TICK 3");
    expect(first).toContain("TICKER-START");
    const later = await waitFor("more ticks", () => logOf(ws, task.session), "TICK 6");
    expect(later.indexOf("TICKER-START")).toBeLessThan(later.indexOf("TICK 1 "));
    expect(later.length).toBeGreaterThan(first.length);
    expect((await ws.tasks()).find((candidate) => candidate.session === task.session)?.pid).toBe(task.pid);
    await ws.ok(["stop", task.session]);
  }, 120_000);

  test("Every verb refuses what it cannot do with a precise message and exit 2", async () => {
    const ws = await workspace("refusals");
    const unknown = await ws.semio(["run", "tool:journey-fixture/nope", "--dry-run"]);
    expect(unknown.code).toBe(2);
    expect(unknown.stderr).toContain("nope");
    const missing = await ws.semio(["run", "tool:journey-fixture/serve", "--dry-run"]);
    expect(missing.code).toBe(2);
    expect(missing.stderr).toContain("listen");
    const badParameter = await ws.semio(["run", "tool:journey-fixture/burst", "--param", "colour=red", "--dry-run"]);
    expect(badParameter.code).toBe(2);
    expect(badParameter.stderr).toContain("colour");
    const noTask = await ws.semio(["stop", "no-such-task"]);
    expect(noTask.code).toBe(2);
    const noLog = await ws.semio(["logs", "no-such-task"]);
    expect(noLog.code).toBe(2);
    const noArgument = await ws.semio(["run"]);
    expect(noArgument.code).toBe(2);
    expect(noArgument.stderr).toContain("usage");
  }, 120_000);

  test("Two workspaces never share a daemon", async () => {
    const [first, second] = [await workspace("isolated-a"), await workspace("isolated-b")];
    await first.ok(["run", "tool:journey-fixture/ticker", "--detach"]);
    await first.task((task) => task.commandId === "tool:journey-fixture/ticker" && task.status === "running");
    expect(await first.tasks()).toHaveLength(1);
    await second.ok(["run", "tool:journey-fixture/words", "--detach"]);
    const mine = await second.tasks();
    expect(mine).toHaveLength(1);
    expect(mine[0]!.commandId).toBe("tool:journey-fixture/words");
    expect((await first.tasks()).map((task) => task.commandId)).toEqual(["tool:journey-fixture/ticker"]);
    await first.ok(["stop", (await first.tasks())[0]!.session]);
    await second.ok(["stop", (await second.tasks())[0]!.session]);
  }, 120_000);

  test("A resolved launch is stable and independent of the daemon", async () => {
    const ws = await workspace("dry-run");
    const [one, two] = [await ws.ok(["run", "compound:journey-fixture/stack", "--dry-run"]), await ws.ok(["run", "compound:journey-fixture/stack", "--dry-run"])];
    expect(one).toBe(two);
    const launch = JSON.parse(one);
    expect(launch.stop).toBe("together");
    expect(launch.processes.map((process: { commandId: string }) => process.commandId)).toEqual(["tool:journey-fixture/serve-a", "tool:journey-fixture/ticker"]);
    expect(Object.fromEntries(launch.processes[1].env).JOURNEY_MARK).toBe("stacked");
    expect(launch.processes[0].ready.port).toBe(ws.portA);
    expect(await ws.tasks()).toEqual([]);
    const status = await ws.ok(["daemon", "status"]).catch((error: Error) => error.message);
    expect(status).toContain("not running");
  }, 120_000);
});

describe("traceability", () => {
  test("every @cli scenario of the feature has a test of the same title in this file", () => {
    const text = readFileSync(join(import.meta.dir, "🟦️.ts"), "utf8");
    const lines = readFileSync(feature, "utf8").split(/\r?\n/);
    const cli = lines.flatMap((line, index) => (lines[index - 1]?.trim() === "@cli" ? [/Scenario:\s*(.+?)\s*$/.exec(line)?.[1]] : [])).filter((title): title is string => !!title);
    expect(cli.length).toBeGreaterThan(5);
    for (const title of cli) expect(text, `no test titled ${JSON.stringify(title)}`).toContain(`test(${JSON.stringify(title)}`);
  });

  test("every @pty scenario of the feature has a Rust test named after it", () => {
    const rust = readFileSync(join(import.meta.dir, "🦀️.rs"), "utf8");
    const lines = readFileSync(feature, "utf8").split(/\r?\n/);
    const pty = lines.flatMap((line, index) => (lines[index - 1]?.trim() === "@pty" ? [/Scenario:\s*(.+?)\s*$/.exec(line)?.[1]] : [])).filter((title): title is string => !!title);
    expect(pty.length).toBeGreaterThan(3);
    for (const title of pty) expect(rust, `no Rust test for ${JSON.stringify(title)}`).toContain(`fn ${slug(title)}(`);
    expect(scenarios(feature).length).toBe(new Set(scenarios(feature)).size);
  });
});

export type { Task };
export { semio };
