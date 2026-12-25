import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {refreshWorkerStatusClientV1, workerStatusClientDigestV1, type WorkerStatusPortsV1} from "./🍎️macos/🟦️.ts";

/** 🧫️ A machine with or without an installed service: the compiler writes a client that passes its self-test, every call and ended process is recorded. */
const machine = (installed: boolean) => {
  const home = mkdtempSync(join(tmpdir(), "worker-client-")), directory = join(home, "status"), calls: string[] = [], killed: number[] = [];
  const app = join(directory, "SemioWorkerStatus.app"), plist = join(home, "Library", "LaunchAgents", "tech.semio.fleet.worker-status.plist"), digest = join(app, "Contents", "Resources", "digest");
  if (installed) {
    for (const [path, content] of [[digest, "old\n"], [plist, "<plist/>"]] as const) {mkdirSync(dirname(path), {recursive: true}); writeFileSync(path, content);}
  }
  const ports: WorkerStatusPortsV1 = {
    uid: 501, user: "worker", home, directory, hostFile: () => "executable", progress: () => {},
    run: (command, args) => {
      calls.push(command === "launchctl" ? `launchctl ${args[0]}` : command.endsWith("SemioWorkerStatus") ? "self-test" : command);
      if (command === "launchctl") return {status: 113, stdout: "", stderr: "Could not find service"};
      if (command === "xcrun") {const output = args[args.indexOf("-o") + 1]!; mkdirSync(dirname(output), {recursive: true}); writeFileSync(output, "#!/bin/sh\nexit 0\n"); chmodSync(output, 0o755); return {status: 0, stdout: "", stderr: ""};}
      if (command === "codesign") return {status: 0, stdout: "", stderr: ""};
      const out = spawnSync(command === "ditto" ? "cp" : command, command === "ditto" ? ["-R", ...args] : [...args], {encoding: "utf8"});
      return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? ""};
    },
    identity: async () => ({pid: 4242, startedAtMs: 1, implementation: "i", client: {state: "running", pid: 4343, restarts: 0}, draining: false}),
    drain: async () => false, probe: async () => "", sleep: async () => {},
    kill: pid => {killed.push(pid); return true;},
  };
  return {home, ports, calls, killed, plist, digest, previous: join(directory, "previous", "SemioWorkerStatus.app", "Contents", "Resources", "digest"), dispose: () => rmSync(home, {recursive: true, force: true})};
};

test.skipIf(process.platform === "win32")("only the menu client is swapped: the service definition and the service stay", async () => {
  const at = machine(true);
  try {
    expect((await refreshWorkerStatusClientV1(at.ports, "en")).action).toBe("installed");
    expect(readFileSync(at.digest, "utf8").trim()).toBe(workerStatusClientDigestV1());
    expect(readFileSync(at.previous, "utf8").trim()).toBe("old");
    expect(readFileSync(at.plist, "utf8")).toBe("<plist/>");
    expect(at.killed).toEqual([4343]);
    expect(at.calls.filter(call => call.startsWith("launchctl ") && call !== "launchctl print")).toEqual([]);
    expect((await refreshWorkerStatusClientV1(at.ports, "en")).action).toBe("unchanged");
    expect(at.killed).toEqual([4343]);
  } finally {at.dispose();}
});

test("a machine without the service is refused and nothing is built", async () => {
  const at = machine(false);
  try {
    expect((await refreshWorkerStatusClientV1(at.ports, "de")).action).toBe("refused");
    expect(at.calls.filter(call => call !== "launchctl print")).toEqual([]);
    expect(at.killed).toEqual([]);
  } finally {at.dispose();}
});
