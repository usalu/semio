/** 🧫️ A console stand-in on 127.0.0.1 that serves the shared dashboard fixtures on every contract route; runs on bun or node. */
import { readFileSync } from "node:fs";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const tests = process.env.FIXTURE_TESTS ?? resolve(here, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/tests");
const port = Number(process.env.FIXTURE_PORT ?? 7820);
const epoch = 1735086000000;
const load = (name: string) => {
  const shift = Date.now() - epoch;
  return JSON.parse(readFileSync(join(tests, name), "utf8"), (_, value) => (typeof value === "number" && value > 1.6e12 && value < 1.9e12 ? value + shift : value));
};

const gateway = load("gateway.json");
const state = load("state.json");
const codebase = load("codebase.json");
if (process.env.SHOWCASE) {
  const showcase = load("showcase.json");
  const merge = (into: any, more: any) => {
    for (const [key, value] of Object.entries<any>(more)) {
      if (Array.isArray(value)) into[key] = [...(into[key] ?? []), ...value];
      else merge((into[key] ??= {}), value);
    }
  };
  merge(state, showcase.state);
  merge(codebase, showcase.codebase);
  merge(gateway.fleet, showcase.fleet);
  merge(gateway.plane, showcase.plane);
  merge(gateway.files, showcase.files);
  merge(gateway.tasks, showcase.tasks);
}
state.localId ??= state.nodes[0]?.id;

const tasks: any[] = gateway.tasks.tasks;
const jobs: any[] = gateway.tasks.jobs;
let daemon = true;
let discoveries = 0;
let sequence = 0;
const watchers = new Set<ServerResponse>();
const outputs = new Map<ServerResponse, string>();
const history = new Map<string, string[]>();
let cutUntil = 0;
const long = ["abcdefghij".repeat(400), "emoji 😀👩‍👩‍👧 äöü 漢字", "\tone tab\t\ttwo tabs", ...Array.from({ length: 80 }, (_, index) => `line ${index + 4}`)].join("\n") + "\n";
const documents = new Map<string, { text: string; revision: number }>([
  ["samples/note.md", { text: "# Note\n\nHello\n", revision: 1 }],
  ["samples/long.txt", { text: long, revision: 1 }],
]);
let preferences = gateway.preferences;

const line = (response: ServerResponse, value: unknown) => response.write(JSON.stringify(value) + "\n");
const data = (text: string) => ({ type: "output", data: Buffer.from(text).toString("base64") });
const push = (value: unknown) => watchers.forEach((watcher) => line(watcher, value));
const emit = (id: string, text: string) => {
  history.set(id, [...(history.get(id) ?? []), text]);
  outputs.forEach((task, response) => task === id && line(response, data(text)));
};

function reply(response: ServerResponse, status: number, value: unknown) {
  response.writeHead(status, { "content-type": "application/json", "cache-control": "no-store" });
  response.end(JSON.stringify(value));
}

const fail = (response: ServerResponse, status: number, code: string, error: string, extra: object = {}) => reply(response, status, { error, code, ...extra });

function stream(response: ServerResponse) {
  response.writeHead(200, { "content-type": "application/x-ndjson", "cache-control": "no-store" });
  response.flushHeaders();
}

function change(task: any, patch: object) {
  Object.assign(task, patch);
  push({ type: "task", task });
}

function launched(id: string) {
  const task = { ...structuredClone(tasks[0] ?? gateway.watch[1].task), id: `run-${++sequence}.0`, incarnation: `instance-${sequence}`, commandId: id, title: id, status: "running", code: null, startedAtMs: Date.now(), endedAtMs: null, readyUrl: null, group: `run-${sequence}`, command: `repo run ${id}` };
  tasks.push(task);
  push({ type: "task", task });
  return task;
}

const banner = [
  "\u001b]0;sample dev\u0007\u001b[1;32m✓\u001b[0m sample dev server \u001b[2mready in 420 ms\u001b[0m\r\n",
  "\u001b[36m➜\u001b[0m  Local:   \u001b[4;36mhttp://127.0.0.1:4173/\u001b[0m\r\n",
  "\u001b[31merror\u001b[0m \u001b[33mwarning\u001b[0m \u001b[34mblue\u001b[0m \u001b[35mmagenta\u001b[0m \u001b[90mgray\u001b[0m \u001b[41;97m on red \u001b[0m \u001b[7m inverse \u001b[0m\r\n",
  "\u001b[38;5;208m256 orange\u001b[0m \u001b[38;2;52;209;191mtruecolor\u001b[0m Umlaute: äöü ÄÖÜ ß 漢字\r\n",
  "┌────────┬────────┐\r\n│ passed │ failed │\r\n└────────┴────────┘\r\n",
  "a very long line that is wider than a phone screen so that horizontal scrolling and the fit width action can be checked 0123456789\r\n",
  "Name? ",
];

function body(request: IncomingMessage): Promise<any> {
  return new Promise((done) => {
    let text = "";
    request.on("data", (chunk) => (text += chunk));
    request.on("end", () => done(text ? JSON.parse(text) : {}));
  });
}

const parameters = (id: string) =>
  id === "repo:ticket.open"
    ? { command: gateway.commands.commands[1], parameters: [{ id: "title", title: "Title", description: "The ticket title.", kind: "text", origin: "tool", required: true, default: null, values: [], suggestions: true }] }
    : gateway.form;

async function route(request: IncomingMessage, response: ServerResponse) {
  const url = new URL(request.url ?? "/", "http://fixture");
  const path = url.pathname;
  const query = url.searchParams;
  console.log(`${request.method} ${path}${url.search}`);
  if (path === "/fixture/drop") {
    [...watchers, ...outputs.keys()].forEach((open) => open.destroy());
    return reply(response, 200, { dropped: true });
  }
  if (path === "/fixture/cut") {
    cutUntil = Date.now() + Number(query.get("hold") ?? 3000);
    [...outputs.keys()].forEach((open) => open.end());
    return reply(response, 200, { cut: true });
  }
  if (path === "/fixture/touch") {
    const document = documents.get(query.get("path") ?? "samples/note.md")!;
    document.text += "Changed elsewhere\n";
    document.revision++;
    return reply(response, 200, { revision: document.revision });
  }
  const token = (request.headers.authorization ?? "").replace("Bearer ", "");
  if (token !== "fixture-token" && token !== "fixture-viewer") return fail(response, 401, "unauthorized", "unauthorized");
  if (path === "/api/state") return reply(response, 200, state);
  if (path === "/api/codebase") return reply(response, 200, { ...codebase, nodes: state.nodes });
  if (token === "fixture-viewer") return fail(response, 403, "forbidden", "read only / nur lesen");
  const input = request.method === "POST" ? await body(request) : {};
  const task = tasks.find((one) => one.id === (input.id ?? query.get("id")));
  switch (`${request.method} ${path}`) {
    case "GET /api/tasks":
      return reply(response, 200, { daemon, tasks, jobs });
    case "GET /api/tasks/watch":
      stream(response);
      watchers.add(response);
      response.on("close", () => watchers.delete(response));
      return void line(response, { type: "tasks", daemon, tasks, jobs });
    case "GET /api/tasks/output":
      if (!task) return fail(response, 404, "unknown_task", "no such task");
      if (Date.now() < cutUntil) return fail(response, 503, "unavailable", "cut");
      stream(response);
      outputs.set(response, task.id);
      response.on("close", () => outputs.delete(response));
      line(response, { type: "replay", truncated: (task.code ?? 0) !== 0 });
      [...banner, ...(history.get(task.id) ?? [])].forEach((text) => line(response, data(text)));
      line(response, { type: "live" });
      if (task.status !== "running") line(response, { type: "end" });
      return;
    case "POST /api/tasks/action":
      if (!task || task.incarnation !== input.incarnation) return fail(response, 409, "stale_task", "the selected task instance is no longer current");
      if (input.action === "restart") change(task, { status: "running", code: null, incarnation: `instance-${++sequence}`, startedAtMs: Date.now(), endedAtMs: null });
      else change(task, { status: input.action === "kill" ? "interrupted" : "exited", code: input.action === "kill" ? null : 0, endedAtMs: Date.now() });
      return reply(response, 200, { task });
    case "POST /api/tasks/group":
      tasks.filter((one) => one.group === input.group).forEach((one) => change(one, { status: "exited", code: 0, endedAtMs: Date.now() }));
      return reply(response, 200, { accepted: true });
    case "POST /api/tasks/forget":
      tasks.splice(tasks.findIndex((one) => one.id === input.id), 1);
      push({ type: "removed", id: input.id });
      return reply(response, 200, { accepted: true });
    case "POST /api/tasks/input": {
      const text = Buffer.from(input.data, "base64").toString();
      emit(input.id, text === "\u0003" ? "^C\r\n" : text.endsWith("\r") ? `${text.slice(0, -1)}\r\nyou typed: ${text.slice(0, -1)}\r\nName? ` : JSON.stringify(text));
      return reply(response, 200, { accepted: true });
    }
    case "POST /api/tasks/resize":
      emit(input.id, `\r\nresized to ${input.cols}x${input.rows}\r\n`);
      return reply(response, 200, { accepted: true });
    case "POST /api/daemon":
      daemon = input.action === "start";
      push(daemon ? { type: "tasks", daemon, tasks, jobs } : { type: "daemon", daemon });
      return reply(response, 200, { daemon });
    case "GET /api/commands":
      return reply(response, 200, { ...gateway.commands, complete: ++discoveries > 3, visited: Math.min(100, discoveries * 30) });
    case "POST /api/commands/refresh":
      discoveries = 0;
      return reply(response, 200, { ...gateway.commands, complete: false, visited: 0 });
    case "GET /api/commands/form":
      return reply(response, 200, parameters(query.get("id") ?? ""));
    case "POST /api/commands/suggest":
      return reply(response, 200, { ...gateway.suggestions, scanning: false });
    case "POST /api/commands/preview":
      return reply(response, 200, { ...gateway.preview, mutating: input.id === "repo:ticket.open" });
    case "POST /api/commands/start": {
      if (input.id === "repo:ticket.open" && !input.confirmed) return fail(response, 409, "confirmation_required", "confirm first");
      return reply(response, 200, { group: `run-${sequence + 1}`, tasks: [launched(input.id)] });
    }
    case "GET /api/plane":
      return reply(response, 200, gateway.plane);
    case "GET /api/plane/run":
      return query.get("id") === gateway.run.id ? reply(response, 200, gateway.run) : reply(response, 404, { error: "missing", code: "missing" });
    case "GET /api/plane/ticket":
      return reply(response, 200, { ...gateway.ticket, id: query.get("id") });
    case "GET /api/fleet":
      if (!["en", "de"].includes(query.get("language") ?? "")) return reply(response, 400, { error: "language must be en or de", code: "invalid" });
      return reply(response, 200, { ...gateway.fleet, range: query.get("range") ?? "1h" });
    case "POST /api/action":
      return reply(response, 200, { message: "accepted" });
    case "GET /api/files": {
      const at = query.get("path") ?? "";
      const entries = at === "" ? [{ name: "samples", path: "samples", directory: true }] : at === "samples" ? gateway.files.entries : [];
      return reply(response, 200, { path: at, entries });
    }
    case "GET /api/files/document": {
      const at = query.get("path")!;
      const document = documents.get(at) ?? { text: gateway.document.text, revision: 1 };
      documents.set(at, document);
      return reply(response, 200, { path: at, text: document.text, revision: `r${document.revision}` });
    }
    case "POST /api/files/save": {
      const document = documents.get(input.path);
      if (!document || input.revision !== `r${document.revision}`) return fail(response, 409, "conflict", "the file changed since it was read", { recoveryPath: "history/c1/note.md" });
      document.text = input.text;
      document.revision++;
      return reply(response, 200, { path: input.path, text: document.text, revision: `r${document.revision}` });
    }
    case "POST /api/files/create":
      return reply(response, 200, { entry: { name: input.path.split("/").pop(), path: input.path, directory: input.directory } });
    case "GET /api/files/entry":
      return reply(response, 200, { path: query.get("path"), revision: "r2" });
    case "POST /api/files/rename":
      return reply(response, 200, { entry: { name: input.destination.split("/").pop(), path: input.destination, directory: false } });
    case "POST /api/files/retain":
      return reply(response, 200, gateway.retained);
    case "GET /api/files/history":
      return reply(response, 200, query.get("cursor") ? { entries: [], next: null } : gateway.history);
    case "GET /api/files/history/entry":
      return reply(response, 200, { document: { path: query.get("path"), text: "Retained text\n", revision: "r0" } });
    case "GET /api/files/history/inspection":
      return reply(response, 200, gateway.inspection);
    case "POST /api/files/history/maintain":
      return reply(response, 200, gateway.inspection);
    case "GET /api/preferences":
      return reply(response, 200, preferences);
    case "POST /api/preferences":
      preferences = { ...preferences, ...input.change };
      return reply(response, 200, preferences);
    default:
      return fail(response, 404, "unknown", `no route ${path}`);
  }
}

setInterval(() => {
  [...watchers, ...outputs.keys()].forEach((open) => line(open, { type: "ping" }));
}, 10_000);

createServer((request, response) => void route(request, response).catch((error) => fail(response, 400, "invalid", String(error)))).listen(port, "127.0.0.1", () =>
  console.log(`fixture console on http://127.0.0.1:${port} (tokens fixture-token, fixture-viewer)`),
);
