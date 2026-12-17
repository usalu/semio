import { readFileSync, writeFileSync } from "node:fs";
import { createIssuedResourceControlV1, receiveScriptProcessInvocation, SCRIPT_PROCESS_INVOCATION_ENV } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../🏗️build/🌡️host-capacity/🟦️.ts";
import {withRepositoryCompilerRuntimeEntriesV1} from "../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { ownGrantEnvironmentV1, playgroundStageFailureV1, playgroundStageGrantMegabytesV1, withPlaygroundStageRuntimeV1, type PlaygroundStageNameV1 } from "./🟦️.ts";
import { runPlaygroundStageFileV1 } from "./🏭️handlers/🟦️.ts";

const [requestFile, resultFile] = process.argv.slice(2);
try {
  if (requestFile === undefined || resultFile === undefined) throw Error("usage: bun 📜️script.ts <request.json> <result.json>");
  const stage = (JSON.parse(readFileSync(requestFile, "utf8")) as { stage: PlaygroundStageNameV1 }).stage;
  const run = (invocation?: Parameters<Parameters<typeof receiveScriptProcessInvocation>[1]>[0]) => runPlaygroundStageFileV1(requestFile, invocation).then(result => writeFileSync(resultFile, JSON.stringify(result)));
  const capacity = (invocation?: Parameters<typeof run>[0]) => withRootCommandCapacityV1("stage:" + stage, async admitted => { Object.assign(process.env, admitted); await run(invocation); }, { megabytes: playgroundStageGrantMegabytesV1(stage), environment: ownGrantEnvironmentV1(process.env) });
  const work=(invocation?:Parameters<typeof run>[0])=>withPlaygroundStageRuntimeV1(invocation,(original,body)=>withRepositoryCompilerRuntimeEntriesV1(readNativeCallerAuthorityV1(original.capabilities).codeRoot,original,createIssuedResourceControlV1(original,"playground:stage:runtime",0),body),capacity);
  if(process.env[SCRIPT_PROCESS_INVOCATION_ENV]===undefined)await work();
  else await receiveScriptProcessInvocation(process.env,work);
  process.exit(0);
} catch (error) {
  const failure = playgroundStageFailureV1(error, process.env);
  console.error(failure.text);
  process.exit(failure.code);
}
