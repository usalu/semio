import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [ownerRoot, implementation, pidText, mode] = process.argv.slice(2);
if (!/^[a-f0-9]{64}$/u.test(implementation ?? "") || !/^[1-9][0-9]*$/u.test(pidText ?? "") || !["--check","--drain"].includes(mode)) throw new Error("Provide an exact implementation, PID and idle drain mode");
const owner = (...segments) => import(pathToFileURL(join(ownerRoot, ...segments)).href);
const [{requestHostStatusV1}, {hostEndpointsV1}, {liveServicesV1}, {stopVerdictV1}] = await Promise.all([
  owner("🚪️client", "🛰️plan", "🟨️.mjs"),
  owner("📨️protocol", "📍️endpoint", "🏠️host", "🟨️.mjs"),
  owner("🏛️service", "🌐️host", "🟨️.mjs"),
  owner("🛡️drain", "🟦️.ts"),
]);
const root = process.cwd(), environment = process.env, platform = process.platform;
const pid = Number(pidText);
const status = await requestHostStatusV1({implementation, root, environment, platform, timeoutMilliseconds: 3000});
if (status?.pid !== pid || status.implementation !== implementation || status.identity?.root !== root ||
    status.owner?.route !== "foreground" || status.queue !== 0 || status.inFlight !== 0 ||
    status.workspaces?.length !== 0 || status.clients > 1 || status.memory?.workers?.some(worker => worker.running)) {
  throw new Error("The requested graph generation is absent, in use or not an idle foreground service");
}
const directory = hostEndpointsV1(implementation, environment, platform).directory;
const matches = liveServicesV1({directory, root}).filter(row => row.pid === pid);
if (matches.length !== 1 || stopVerdictV1({clients: matches[0].clients, force: false}).action !== "stop") {
  throw new Error("A live run still owns the service or its registration changed");
}
if (mode === "--drain") process.kill(pid, "SIGTERM");
console.log(JSON.stringify({pid, implementation, rssMb: status.rssMb, action: mode === "--drain" ? "draining" : "idle"}));
