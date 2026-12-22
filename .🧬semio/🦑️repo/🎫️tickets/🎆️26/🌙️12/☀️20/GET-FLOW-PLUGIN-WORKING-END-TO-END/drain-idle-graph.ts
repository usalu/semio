import {realpathSync} from "node:fs";
import {join} from "node:path";

const cwd = realpathSync(process.cwd());
const resident = join(cwd, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident");
const {runHostCommandV1} = await import(join(resident, "⌨️command/🌐️host/🟨️.mjs"));
const {requestHostStatusV1} = await import(join(resident, "🚪️client/🛰️plan/🟨️.mjs"));
const {liveServicesV1} = await import(join(resident, "🏛️service/🌐️host/🟨️.mjs"));
const [expectedPid, implementation] = process.argv.slice(2);
const pid = Number(expectedPid);
if (!Number.isSafeInteger(pid) || pid <= 1 || !/^[a-f0-9]{64}$/.test(implementation ?? "")) throw Error("The confirmed graph service identity is required");

const status = await requestHostStatusV1({implementation, root:cwd});
if (status?.pid !== pid || status?.implementation !== implementation || status?.identity?.root !== cwd
    || status.clients !== 1 || status.queue !== 0 || status.inFlight !== 0) throw Error("The confirmed graph service is unavailable or in use");
const listed = liveServicesV1({directory:status.identity.directory, root:cwd});
if (listed.length !== 1 || listed[0].pid !== pid || listed[0].clients.length !== 0 || listed[0].busy !== 0
    || listed[0].stopping) throw Error("The graph service descriptor changed or reports live clients");

process.exitCode = await runHostCommandV1({args:["stop"], languages:["en", "de"], implementation, cwd});
