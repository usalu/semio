import { isAbsolute } from 'node:path';
import { Script, ScriptRouter, findWorkspaceRoot } from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts';
import { ComponentsScript, parseComponentIterationV1 } from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts';
import { runWorkspaceScriptMain } from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts';
import { withRootCommandCapacityV1 } from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts';
import { createNativeBuildCallerCapabilitiesV1, readOwnedBuildInvocationV1 } from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts';
const usage = 'iterate-root.ts [--check] <process-extension-robotic|process-extension-wood> --source-snapshot <absolute-path> --published-emitter <pin>';
const root = findWorkspaceRoot(import.meta.dirname);
const args = process.argv.slice(2);
if (args.length === 1 && args[0] === '--help') console.log(usage);
else {
  const check = args[0] === '--check';
  const selection = check ? args.slice(1) : args;
  const parsed = parseComponentIterationV1(selection);
  if (!parsed || !['process-extension-robotic','process-extension-wood'].includes(parsed.pluginId) || typeof parsed.snapshotSources !== 'string' || !isAbsolute(parsed.snapshotSources) || !parsed.publishedEmitter || (process.env.SEMIO_BUILD_MODE && process.env.SEMIO_BUILD_MODE !== 'prototype')) throw Error(usage);
  const request = ['components','iterate',...selection];
  class CheckScript extends Script {
    async run(segments: string[]) {
      const original = readOwnedBuildInvocationV1(root, this.invocation, ['components',...segments]);
      if (original.buildMode !== 'prototype' || !parseComponentIterationV1(segments.slice(1))) throw Error('exact prototype iteration authority required');
      console.log('Original component iteration authority verified; no build started');
    }
  }
  const router = new ScriptRouter(root,root).register('components',check ? CheckScript : ComponentsScript);
  await withRootCommandCapacityV1('root:components iterate '+parsed.pluginId, (capacityEnvironment,capacityPending) => runWorkspaceScriptMain(router, {
    argv: request, capacityEnvironment, capacityPending,
    freshCapabilities: async () => createNativeBuildCallerCapabilitiesV1(root,request,'components',{...process.env,...capacityEnvironment,SEMIO_BUILD_MODE:'prototype'}),
  }));
}
