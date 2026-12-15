import { readFileSync, writeFileSync } from "node:fs";
import { receiveScriptProcessInvocation, SCRIPT_PROCESS_INVOCATION_ENV } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../🏗️build/🌡️host-capacity/🟦️.ts";
import { ownGrantEnvironmentV1, playgroundStageGrantMegabytesV1, type PlaygroundStageNameV1 } from "./🟦️.ts";
import { runPlaygroundStageFileV1 } from "./🏭️handlers/🟦️.ts";

const [requestFile, resultFile] = process.argv.slice(2);
try {
  if (requestFile === undefined || resultFile === undefined) throw Error("usage: bun 📜️script.ts <request.json> <result.json>");
  const stage = (JSON.parse(readFileSync(requestFile, "utf8")) as { stage: PlaygroundStageNameV1 }).stage;
  const run = (invocation?: Parameters<Parameters<typeof receiveScriptProcessInvocation>[1]>[0]) => runPlaygroundStageFileV1(requestFile, invocation).then(result => writeFileSync(resultFile, JSON.stringify(result)));
  const work = () => process.env[SCRIPT_PROCESS_INVOCATION_ENV] === undefined ? run() : receiveScriptProcessInvocation(process.env, run);
  await withRootCommandCapacityV1("stage:" + stage, async admitted => { Object.assign(process.env, admitted); await work(); }, { megabytes: playgroundStageGrantMegabytesV1(stage), environment: ownGrantEnvironmentV1(process.env) });
  process.exit(0);
} catch (error) {
  console.error(error instanceof Error ? (error.stack ?? error.message) : String(error));
  process.exit(1);
}
