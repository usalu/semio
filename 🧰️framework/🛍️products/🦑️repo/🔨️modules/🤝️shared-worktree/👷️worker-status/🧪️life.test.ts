/** 🧪️ Law test of the host preflight and the life probe of the worker status install (2026-12-21, g1-m18 stalled 14 min and ran no service afterwards; `🧬️service.json#/$defs/action`): the shared vectors are valid by their schemas (Ajv), the pure rules give their expectations, and the independent Python oracles (plistlib, SQLite, the third-party jsonschema where installed) agree case by case; the life definition of the real rendered agent differs from it exactly as plistlib predicts.
 * @see ./🧪️life.json
 * @see ./🧪️life.py
 * @see ./🧪️host-preflight.json
 * @see ./🧪️host-preflight.py */
import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";
import {renderWorkerStatusAgentV1, workerStatusConsentSubjectV1, workerStatusHostPreflightV1, workerStatusLifeAgentV1, type WorkerStatusHostFileV1} from "./🍎️macos/🟦️.ts";
import {workerStatusLifeVerdictV1} from "./💓️life/🟦️.ts";
import {workerStatusLifeUnitV1, workerStatusLinuxLifeLookV1} from "./🐧️linux/🟦️.ts";
import {workerStatusWindowsLifeLookV1} from "./🪟️windows/🟦️.ts";
import {workerStatusLifecycleV1} from "./🟨️status.mjs";
import service from "./🧬️service.json";
import life from "./🧪️life.json";
import lifeSchema from "./🧪️life.schema.json";
import hosts from "./🧪️host-preflight.json";
import hostSchema from "./🧪️host-preflight.schema.json";
import readiness from "../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🚦️readiness/🧬️schema/🔣️.json";

const python = testPythonV1() ?? Bun.which("python3") ?? "python3";
const oracle = (name: string): unknown => {
  const done = spawnSync(python, ["-I", fileURLToPath(new URL(name, import.meta.url))], {encoding: "utf8"});
  if (done.status !== 0) throw Error(`${name} ${done.status}: ${done.stderr}${done.stdout}`);
  return JSON.parse(done.stdout);
};

test("the vectors are valid by their schemas and every state they name is a state of the service schema", () => {
  const ajv = new Ajv({allErrors: true, strict: false});
  for (const [schema, data] of [[lifeSchema, life], [hostSchema, hosts]] as const) {
    const validate = ajv.compile(schema);
    expect(validate(data), JSON.stringify(validate.errors)).toBe(true);
  }
  expect(new Set(life.verdicts.map(row => row.expected))).toEqual(new Set(service.$defs.life.enum));
  expect(new Set(hosts.map(row => row.expected))).toEqual(new Set(service.$defs.hostPreflight.enum));
  const actions = service.$defs.action.oneOf.map(entry => entry.const);
  expect(new Set(actions).size).toBe(actions.length);
  expect(new Set(service.$defs.episode.properties.state.enum)).toEqual(new Set([...service.$defs.hostPreflight.enum.filter(state => state !== "ready"), "host-not-applicable", "consent-pending", "start-hung"]));
  expect(service.$defs.hostState.$ref).toEndWith("🏠️host/🚦️readiness/🧬️schema/🔣️.json#/definitions/Record");
  expect(readiness.definitions.State.enum).toEqual(["built", "present", "missing", "grant-pending", "not-applicable"]);
  for (const state of service.$defs.episode.properties.state.enum) expect(actions).toContain(state);
  expect(workerStatusLifecycleV1.lifeMilliseconds % workerStatusLifecycleV1.pollMilliseconds).toBe(0);
  expect(workerStatusLifecycleV1.lifeMilliseconds).toBeLessThan(workerStatusLifecycleV1.answerMilliseconds);
});

test("the life verdicts and consent subjects equal the vectors and the Python oracle", () => {
  const other = oracle("./🧪️life.py") as {verdicts: Record<string, string>; subjects: Record<string, unknown>};
  for (const row of life.verdicts) {
    const verdict = workerStatusLifeVerdictV1(row.look);
    expect(verdict, row.name).toBe(row.expected as typeof verdict);
    expect(other.verdicts[row.name], row.name).toBe(verdict);
  }
  for (const row of life.subjects) {
    const subject = workerStatusConsentSubjectV1(row.plist, row.home);
    expect(subject, row.name).toEqual(row.expected);
    expect(other.subjects[row.name], row.name).toEqual(subject);
  }
});

test("the life unit of Linux and the looks of systemd and the Windows task equal the vectors and the Python oracle", () => {
  const other = oracle("./🧪️life.py") as {linuxUnits: Record<string, string | null>; linuxLooks: Record<string, unknown>; windowsLooks: Record<string, unknown>};
  for (const row of life.linuxUnits) expect(workerStatusLifeUnitV1(row.unit, row.marker) ?? null, row.name).toBe(other.linuxUnits[row.name]!);
  expect(Object.values(other.linuxUnits).filter(unit => unit === null)).toHaveLength(2);
  for (const [rows, look, text] of [[life.linuxLooks, workerStatusLinuxLifeLookV1, "show"], [life.windowsLooks, workerStatusWindowsLifeLookV1, "look_text"]] as const) {
    const answers = rows === life.linuxLooks ? other.linuxLooks : other.windowsLooks;
    for (const row of rows) {
      const seen = look((row as Record<string, unknown>)[text] as string, row.marked, row.elapsedMilliseconds), {elapsedMilliseconds: _, ...shown} = seen;
      expect({look: shown, verdict: workerStatusLifeVerdictV1(seen)}, row.name).toEqual({look: row.look, verdict: row.verdict as ReturnType<typeof workerStatusLifeVerdictV1>});
      expect(answers[row.name], row.name).toEqual({look: shown, verdict: workerStatusLifeVerdictV1(seen)});
    }
  }
});

test("the host preflight equals the vectors and the Python oracle", () => {
  const other = oracle("./🧪️host-preflight.py") as Record<string, string>;
  for (const row of hosts) {
    const state = workerStatusHostPreflightV1(row.plist, () => row.file as WorkerStatusHostFileV1);
    expect(state, row.name).toBe(row.expected as typeof state);
    expect(other[row.name], row.name).toBe(state);
  }
});

test("the life definition of the real agent changes only its label, its keep-alive and the arguments after the script, as plistlib predicts", () => {
  const home = "/Users/worker & co", rendered = renderWorkerStatusAgentV1(readTopologyV1(), "g1", {home, user: "worker", worktree: `${home}/Documents/semio`, language: "en"});
  const marker = `${home}/Library/Application Support/semio/fleet/worker-status/life/0f5c8a52-3b1e-4d7a-9c2e-6a1b2c3d4e5f.json`, agent = workerStatusLifeAgentV1(rendered, marker)!;
  expect(workerStatusLifeAgentV1("<key>ProgramArguments</key><array><string>/h</string><string>serve</string></array>", marker)).toBeUndefined();
  const lint = spawnSync("plutil", ["-lint", "-"], {input: agent, encoding: "utf8"});
  if (lint.error === undefined) expect(lint.stdout).toContain("OK");
  const script = `import plistlib,sys,json
before,after=plistlib.loads(sys.argv[1].encode()),plistlib.loads(sys.argv[2].encode())
args=before['ProgramArguments'];cut=args.index('./📜️script.ts')+1
want=dict(before,Label=before['Label']+'.life',KeepAlive=False,ProgramArguments=args[:cut]+['life',sys.argv[3]])
print(json.dumps({'same':want==after,'arguments':after['ProgramArguments']}))`;
  const done = spawnSync(python, ["-I", "-c", script, rendered, agent, marker], {encoding: "utf8"});
  expect(done.status, done.stderr).toBe(0);
  const answer = JSON.parse(done.stdout) as {same: boolean; arguments: string[]};
  expect(answer.same).toBe(true);
  expect(answer.arguments.slice(-3)).toEqual(["./📜️script.ts", "life", marker]);
  expect(answer.arguments[0]).toEndWith("/SemioFleetHost.app/Contents/MacOS/SemioFleetHost");
});
