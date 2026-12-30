import { realpathSync } from "node:fs";
import { basename, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [cache, lane, snapshot, deadline] = process.argv.slice(2);
const holdUntilMs = Number(deadline);
if (!cache || !lane || !snapshot || !Number.isSafeInteger(holdUntilMs) ||
    basename(cache) !== "u" || resolve(cache) !== cache || realpathSync(cache) !== cache) {
  throw Error("The exact unit cache, lane, snapshot and restart deadline are required");
}

const source = (path: string) => pathToFileURL(resolve(process.cwd(), path)).href;
const { readLaneV1, surrenderGuardedLaneRestartHoldV1 } = await import(source("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));
const { agentSessionAddressV1, currentAgentSessionV1 } = await import(source("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts"));
const session = currentAgentSessionV1({ environment: process.env });
const caller = { session: agentSessionAddressV1(session), agent: session.agent.id };
const laneRecord = readLaneV1(cache, lane);
if (!laneRecord?.workspace || !laneRecord.crateKey || !laneRecord.origin ||
    laneRecord.session !== caller.session || laneRecord.agent !== caller.agent ||
    laneRecord.holdUntilMs !== holdUntilMs) {
  throw Error("The restart promise is not owned by this exact session");
}
const expected = {
  workspace: laneRecord.workspace,
  crateKey: laneRecord.crateKey,
  origin: laneRecord.origin,
  ...caller,
  snapshotRoot: snapshot,
  holdUntilMs,
};
if (!surrenderGuardedLaneRestartHoldV1(cache, lane, expected, caller, Date.now())) {
  throw Error("The original idle lane did not match the restart promise");
}
console.log(JSON.stringify({ lane, surrenderedUntilMs: holdUntilMs }));
