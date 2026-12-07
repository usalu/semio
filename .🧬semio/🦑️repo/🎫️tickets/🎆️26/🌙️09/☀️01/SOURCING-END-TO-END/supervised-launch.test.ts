import { strict as assert } from "node:assert";
import { selectLease, ensureStable, assertLauncherAlive, parseBrowserReceipt, journeyCommand, failureEvidence } from "./supervised-launch.ts";
const old = { owner: "owner", pid: 81747, startedAtMs: 100, origin: "http://127.0.0.1:58785", state: "serving", variant: "sourcing" };
const fresh = { ...old, pid: 81800, startedAtMs: 200, origin: "http://127.0.0.1:60000" };
const ancestry = [{ pid: 81800, started: "child" }, { pid: 79553, started: "root" }, { pid: 79552, started: "supervisor" }];
assert.equal(selectLease([old], old, 79552, ancestry), undefined);
assert.deepEqual(selectLease([old, fresh], old, 79552, ancestry), fresh);
assert.throws(() => selectLease([fresh, {...fresh, pid:81801}], old, 79552, ancestry));
assert.equal(selectLease([fresh], old, 79552, []), undefined);
assert.throws(() => selectLease([{...fresh, startedAtMs:100}], old, 79552, ancestry));
ensureStable(fresh, fresh, ancestry, 79552);
assert.throws(() => ensureStable(fresh, {...fresh, pid:81801}, ancestry, 79552));
assert.throws(() => ensureStable(fresh, fresh, [], 79552));
console.log("supervised launch fixtures passed");

assert.throws(() => assertLauncherAlive(true, "supervisor", "supervisor", "root", "root"));
assert.throws(() => assertLauncherAlive(false, "supervisor", "changed", "root", "root"));
assert.throws(() => assertLauncherAlive(false, "supervisor", "supervisor", "root", undefined));
assertLauncherAlive(false, "supervisor", "supervisor", "root", "root");
assert.deepEqual(parseBrowserReceipt('progress\n{"url":"http://127.0.0.1:60000/","activated":[],"outcomes":[]}\n'), {url:"http://127.0.0.1:60000/", activated:[], outcomes:[]});
assert.throws(() => parseBrowserReceipt('progress only'));

assert.deepEqual(parseBrowserReceipt(JSON.stringify({url:"http://127.0.0.1:60000/",activated:[{pluginId:"sourcing",artifactSha256:"a".repeat(64),ignored:"secret"}],outcomes:[{locale:"en-US",ready:true,panels:["Pool"]}]})),{url:"http://127.0.0.1:60000/",activated:[{pluginId:"sourcing",artifactSha256:"a".repeat(64)}],outcomes:[{locale:"en-US",ready:true,panels:["Pool"]}]});

assert.deepEqual(journeyCommand("fixture.sh"), ["tools", "exec", "--light", "python", "--", "-c", 'import subprocess,sys; sys.exit(subprocess.call(["sh",sys.argv[1]]))', "fixture.sh"]);

assert.deepEqual(failureEvidence("readiness"), {stage:"readiness"});
assert.deepEqual(failureEvidence("startup"), {stage:"startup"});
assert.deepEqual(failureEvidence("journeys"), {stage:"journeys"});
