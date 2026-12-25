import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {spawnSync} from "node:child_process";
import {mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {createServer} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {dashboardBrowserPlanV1, dashboardEnvironmentV1, dashboardPortsV1, dashboardRecordV1, dashboardRedirectV1, dashboardTerminalPlanV1, runDashboardV1, type DashboardEventV1, type DashboardPortsV1, type DashboardVerbV1} from "./🟦️.ts";
import fixture from "./🧪️dashboard.json";
import schema from "./🧬️dashboard.json";

const ajv = new Ajv2020({allErrors: true}).addSchema(schema, "dashboard");
const validate = (name: string) => ajv.getSchema(`dashboard#/$defs/${name}`)!;
const here = (name: string) => fileURLToPath(new URL(name, import.meta.url));
const folder = () => mkdtempSync(join(tmpdir(), "dashboard-"));
const freePort = () => new Promise<number>(done => {const server = createServer(); server.listen(0, "127.0.0.1", () => {const {port} = server.address() as {port: number}; server.close(() => done(port));});});

/** 🧫️ A fake `repo`: `old` knows no console verbs, `broken` fails to serve; `dashboard web` serves the authenticated probe route with the token of `access`. */
const fake = (directory: string) => {
  const script = join(directory, "fake.mjs"), calls = join(directory, "calls.jsonl"), mode = join(directory, "mode");
  writeFileSync(mode, "new");
  writeFileSync(script, `import {appendFileSync, existsSync, readFileSync, writeFileSync} from "node:fs";
import {createServer} from "node:http";
const args = process.argv.slice(2), mode = readFileSync(${JSON.stringify(mode)}, "utf8"), data = process.env.SEMIO_DASHBOARD_DATA;
appendFileSync(${JSON.stringify(calls)}, JSON.stringify({args, capacity: process.env.SEMIO_HOST_CAPACITY ?? null, language: process.env.SEMIO_LANGUAGE}) + "\\n");
if (mode === "old") {console.error("usage"); process.exit(2);}
if (args.includes("--help")) console.log("web [127.0.0.1:7820] | tui | cli [codebase]");
else if (mode === "broken") {console.error("address unusable"); process.exit(1);}
else {
  if (!existsSync(data + "/access")) writeFileSync(data + "/access", "f".repeat(64), {mode: 0o600});
  const token = readFileSync(data + "/access", "utf8"), [host, port] = args[2].split(":");
  console.error("http://" + args[2] + "  " + data + "/access");
  createServer((request, response) => {response.statusCode = request.headers.authorization === "Bearer " + token ? 200 : 401; response.end("{}");}).listen(Number(port), host);
}
`);
  return {program: [process.execPath, script], mode: (value: "new" | "old" | "broken") => writeFileSync(mode, value), calls: () => {try {return readFileSync(calls, "utf8").trim().split("\n").map(line => JSON.parse(line) as {args: string[]; capacity: string | null; language: string});} catch {return [];}}};
};

/** 🧫️ A fake account: the real ports with a fake `repo` on a free port; browser and terminal starts are recorded with what the redirect page held. */
const account = async (platform: NodeJS.Platform = "darwin") => {
  const directory = join(folder(), "status"), worktree = folder(), repo = fake(worktree), port = await freePort();
  const started: {argv: readonly string[]; page?: string; mode?: number}[] = [], failure = {browser: ""};
  const real = dashboardPortsV1({environment: {...process.env, DISPLAY: ":0", SEMIO_HOST_CAPACITY: "off", SEMIO_DASHBOARD_DATA: "", SEMIO_DASHBOARD_TOKEN: ""}, directory, worktree, language: "en", program: repo.program, port, platform});
  const ports: DashboardPortsV1 = {
    ...real, startMs: 8000, openMs: 1,
    which: name => name === "xterm",
    start: async argv => {
      const target = argv.at(-1)!;
      started.push(target.endsWith(".html") ? {argv, page: readFileSync(target, "utf8"), mode: statSync(target).mode & 0o777} : {argv});
      return failure.browser === "" ? {} : {error: failure.browser};
    },
  };
  const run = async (verb: DashboardVerbV1) => {const events: DashboardEventV1[] = []; const code = await runDashboardV1(verb, ports, event => events.push(event)); for (const event of events) expect(validate("event")(event)).toBe(true); return {code, events, last: events.at(-1)!};};
  const close = async () => {const record = dashboardRecordV1(directory); if (record) ports.terminate(record.pid); rmSync(directory, {recursive: true, force: true}); rmSync(worktree, {recursive: true, force: true});};
  return {directory, worktree, repo, port, ports, started, failure, run, close};
};

test("fixtures satisfy the schema", () => {
  for (const event of fixture.events) expect(validate("event")(event)).toBe(true);
  expect(validate("event")({state: "running", view: "web", url: "http://0.0.0.0:1", reused: false, stoppable: true})).toBe(false);
});

test("terminal plans, browser plans and the child environment of every platform", () => {
  for (const row of fixture.terminals) {
    const plan = dashboardTerminalPlanV1({...row, platform: row.platform as NodeJS.Platform, environment: row.environment as Record<string, string>, language: row.language as "en" | "de", which: name => (row.installed as string[]).includes(name)});
    if ("error" in row) expect("error" in plan ? plan.error.key : plan).toBe(row.error!);
    else {expect(plan).toEqual(row.expected!); expect(validate("plan")(plan)).toBe(true);}
  }
  for (const row of fixture.browsers) expect(dashboardBrowserPlanV1(row.platform as NodeJS.Platform, row.environment as Record<string, string>, row.target)).toEqual(row.expected);
  expect(dashboardEnvironmentV1(fixture.environment.input, fixture.environment.language as "de")).toEqual(fixture.environment.expected);
});

test("an independent reader agrees on the quoting, the redirect and the events", () => {
  const directory = folder(), page = join(directory, "page.html");
  try {
    writeFileSync(page, dashboardRedirectV1(fixture.redirect.address, fixture.redirect.token));
    const answer = spawnSync(process.platform === "win32" ? "python" : "python3", ["-I", here("./🧪️dashboard.py"), here("./🧬️dashboard.json"), here("./🧪️dashboard.json"), page], {encoding: "utf8"});
    expect(answer.stderr).toBe("");
    const oracle = JSON.parse(answer.stdout) as {words: Record<string, string[]>; location: string; events: boolean[] | null};
    expect(oracle.location).toBe(fixture.redirect.location);
    for (const row of fixture.terminals) if ("words" in row) expect(oracle.words[row.name]).toEqual(row.words!);
    if (oracle.events !== null) expect(oracle.events).toEqual(fixture.events.map(() => true));
  } finally {rmSync(directory, {recursive: true, force: true});}
});

test("the web dashboard starts once, is reused, keeps the token out of arguments and logs, and stops", async () => {
  const at = await account();
  try {
    const [first, second] = await Promise.all([at.run("web"), at.run("web")]);
    expect([first.code, second.code]).toEqual([0, 0]);
    expect([first.last, second.last].map(event => event.state === "running" && event.reused).sort()).toEqual([false, true]);
    expect(at.repo.calls().filter(call => !call.args.includes("--help"))).toEqual([{args: ["dashboard", "web", `127.0.0.1:${at.port}`], capacity: null, language: "en"}]);
    const record = dashboardRecordV1(at.directory)!, token = readFileSync(join(record.dataDirectory, "access"), "utf8");
    expect(validate("record")(record)).toBe(true);
    for (const start of at.started) {
      expect(start.argv.join(" ")).not.toContain(token);
      expect(start.page).toContain(`#token=${token}`);
      if (process.platform !== "win32") expect(start.mode).toBe(0o600);
    }
    for (const name of ["web.log", "web.json"]) expect(readFileSync(join(at.directory, name), "utf8")).not.toContain(token);
    expect(readdirSync(at.directory).filter(name => name.startsWith("open-"))).toEqual([]);
    expect((await at.run("status")).last).toMatchObject({state: "running", stoppable: true});
    expect((await at.run("stop")).last).toEqual({state: "stopped", view: "web"});
    expect((await at.run("status")).last).toEqual({state: "stopped", view: "web"});
    expect(dashboardRecordV1(at.directory)).toBeUndefined();
  } finally {await at.close();}
}, 30000);

test("a dashboard started by hand in the worktree is reused and not stopped", async () => {
  const at = await account(), data = join(at.worktree, ".cache", "dashboard");
  mkdirSync(data, {recursive: true});
  const child = at.ports.detach([...at.repo.program, "dashboard", "web", `127.0.0.1:${at.port}`], {cwd: at.worktree, environment: {...dashboardEnvironmentV1(process.env, "en"), SEMIO_DASHBOARD_DATA: data}, log: join(at.worktree, "hand.log")});
  try {
    while ((await at.run("status")).last.state === "stopped") await at.ports.sleep(50);
    expect((await at.run("web")).last).toMatchObject({state: "running", reused: true, stoppable: false});
    expect((await at.run("stop")).last).toMatchObject({state: "failed", error: {key: "dashboard.not-ours"}});
    rmSync(join(data, "access"));
    expect((await at.run("web")).last).toMatchObject({state: "failed", error: {key: "dashboard.port-taken"}});
  } finally {at.ports.terminate(child.pid); await at.close();}
}, 30000);

test("an installed repo without the console says so and opens nothing", async () => {
  for (const verb of ["web", "tui"] as const) {
    const at = await account();
    try {
      at.repo.mode("old");
      expect((await at.run(verb)).last).toMatchObject({state: "failed", error: {key: "dashboard.unsupported"}});
      expect(at.started).toEqual([]);
    } finally {await at.close();}
  }
});

test("a failed start and a missing browser are reported with their reason", async () => {
  const at = await account();
  try {
    at.repo.mode("broken");
    const broken = (await at.run("web")).last;
    expect(broken).toMatchObject({state: "failed", error: {key: "dashboard.start-failed"}});
    expect(broken.state === "failed" && broken.error.en).toContain("address unusable");
    expect(dashboardRecordV1(at.directory)).toBeUndefined();
    at.repo.mode("new");
    at.failure.browser = "no opener";
    expect((await at.run("web")).last).toMatchObject({state: "failed", error: {key: "dashboard.no-browser"}});
  } finally {await at.close();}
}, 30000);

test("the terminal dashboard opens in the worktree on every platform", async () => {
  for (const platform of ["darwin", "win32", "linux"] as const) {
    const at = await account(platform);
    try {
      expect((await at.run("tui")).events.map(event => event.state)).toEqual(["starting", "opened"]);
      expect(at.started.length).toBe(1);
      if (platform === "darwin") expect(readFileSync(join(at.directory, "dashboard.command"), "utf8")).toContain(`cd '${at.worktree}'`);
      else if (platform === "win32") expect(readFileSync(join(at.directory, "dashboard.cmd"), "utf8")).toContain("dashboard tui");
      else expect(at.started[0]!.argv.join(" ")).toContain("dashboard tui");
    } finally {await at.close();}
  }
});
