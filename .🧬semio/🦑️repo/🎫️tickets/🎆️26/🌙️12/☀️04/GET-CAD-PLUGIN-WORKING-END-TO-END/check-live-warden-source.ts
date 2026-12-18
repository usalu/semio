import { readFileSync } from "node:fs";
import { join } from "node:path";
import { hostWardenCodeDigestV1, hostWardenDirectoryV1, wardenProcessStartV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import { readProcessStartV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const directory = hostWardenDirectoryV1();
const state = JSON.parse(readFileSync(join(directory, "state.json"), "utf8"));
const lock = JSON.parse(readFileSync(join(directory, "lock.json"), "utf8"));
const current = hostWardenCodeDigestV1();
const ownerCommand = process.platform === "darwin" && Number.isSafeInteger(state.pid) && state.pid === lock.pid
  ? Bun.spawnSync(["/bin/ps", "-ww", "-p", String(state.pid), "-o", "command="], {stderr:"ignore", maxBuffer:16384}).stdout.toString().trim()
  : "";
const ownerEntry = ownerCommand.match(/ (\/[^\n]*?warden\/[^\n]*?\.ts)(?: |$)/u)?.[1];
const ownerProgram = ownerCommand.split(" ", 1)[0]?.split("/").at(-1);
console.log(JSON.stringify({
  liveSource: current,
  activeSource: state.code,
  activePid: state.pid,
  ownerEntry,
  ownerProgram,
  launchOptionsBeforeScript: ownerEntry ? /\s--/.test(ownerCommand.slice(0, ownerCommand.indexOf(ownerEntry))) : undefined,
  scoped: /(?:^|\s)--within(?:\s|$)/u.test(ownerCommand),
  nativeBirth: readProcessStartV1(state.pid),
  agreesWithLockBirth: wardenProcessStartV1(state.pid) === lock.start,
  observedAt: new Date(state.atMs).toISOString(),
  mode: state.mode,
  pressure: state.host.pressure,
  locked: state.pid === lock.pid,
  matches: state.code === current,
}));
