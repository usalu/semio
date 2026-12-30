import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./existing-mounted-guard.json" with {type:"json"};

const source = ts.createSourceFile("command.ts", readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
const declarations = ["persistentOptionsGuardV1", "persistentGuard", "completePersistentReceiver"].map(name => {
 const declaration = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
 if (!declaration) throw Error(`Mounted image guard function missing: ${name}`);
 return declaration.getText(source);
});
const js = ts.transpileModule(declarations.join("\n") + "\nreturn {persistentOptionsGuardV1, completePersistentReceiver};", {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

test.each(fixture)("$name", async row => {
 using db = new Database(":memory:");
 const oracle = db.query("SELECT CASE WHEN ?1 AND ?2 = 'shared' THEN 'existing' WHEN ?3 THEN 'queued' ELSE 'immediate' END AS route").get(Number(row.strict), row.mode, Number(row.wait)) as {route:string};
 expect(oracle.route).toBe(row.route);

 const abort = new AbortController(), control = {signal:abort.signal}, fault = Error(row.fault ?? "unused"), calls: string[] = [];
 if (row.fault === "cancelled") abort.abort(fault);
 const lease = {release() {}};
 const record = (route:string, request:{directory:string;resource:string;signal:AbortSignal;control:unknown;mode?:string;timeoutMs?:number}) => {
  calls.push(route);
  expect(request.directory).toBe("/fixture/leases");
  expect(request.resource).toBe("native-fixed-image:/fixture/image");
  expect(request.signal).toBe(abort.signal);
  expect(request.control).toBe(control);
  if (route === "existing") {
   expect(request.timeoutMs).toBeUndefined();
   request.signal.throwIfAborted();
   if (row.fault) throw fault;
  } else {
   expect(request.mode).toBe(row.mode);
   expect(request.timeoutMs).toBe(route === "immediate" ? 0 : undefined);
  }
  return lease;
 };
 const ports = {
  waitingForAdmissionV1: async (run: () => Promise<unknown>) => run(),
  acquireExistingSharedResourceLeaseV1: async (request: Parameters<typeof record>[1]) => record("existing", request),
  acquireQueuedResourceLease: async (request: Parameters<typeof record>[1]) => record("queued", request),
  acquireResourceLease: async (request: Parameters<typeof record>[1]) => record("immediate", request),
  randomBytes: () => Buffer.alloc(16),
  checkResourceLeaseControl: () => undefined,
  acceptNativeImageBorrowerV1: () => {calls.push("borrow");},
  inspectPersistentReceiver: async () => {calls.push("inspect");return "mounted";}
 };
 const guard = new Function(...Object.keys(ports), js)(...Object.values(ports));
 const options = {directory:"/fixture/image",leaseDirectory:"/fixture/leases",existingLeaseOnly:row.strict,control};
 if ("transition" in row && row.transition) {
  const image = {async recheck() {calls.push("recheck");}};
  const receiver = {options, incomingControl:control, facts:{}, image, stage:"acknowledged", existingOnly:"remounting",
   guard:{release() {calls.push("release-writer");}}};
  await expect(guard.completePersistentReceiver(receiver)).resolves.toBe(image);
  expect(receiver.stage).toBe("ready");
  expect(calls).toEqual(["release-writer", oracle.route, "borrow", "inspect", "recheck"]);
  return;
 }
 const result = guard.persistentOptionsGuardV1(options, row.mode, control, row.wait);
 if (row.fault) await expect(result).rejects.toBe(fault);
 else await expect(result).resolves.toBe(lease);
 expect(calls).toEqual([oracle.route]);
});
