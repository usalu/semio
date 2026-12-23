import { readFileSync } from "node:fs";
import { validateJsonSchemaSubset } from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { refuseDevV1 } from "../../../📖️texts/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import type { PlaygroundStageNameV1 } from "../🟦️.ts";

type StageRequest = Readonly<{ version: 1; stage: PlaygroundStageNameV1; workspace: string }> & Readonly<Record<string, unknown>>;

const requireInvocation = (invocation: ScriptInvocation | undefined, stage: string): ScriptInvocation => {
  if (invocation === undefined) throw refuseDevV1("invalid", "playground.stage-requires-the-launch", { stage });
  return invocation;
};

/** 🏭️ Runs the body of one stage inside the child process that owns it. The bodies are the same functions the launch used to call in process; the playground module is loaded here, in the short-lived child, and never in the long-lived server.
 * @see ../🟦️.ts the client that spawns this child */
export async function runPlaygroundStageV1(request: StageRequest, invocation?: ScriptInvocation): Promise<Record<string, unknown>> {
  if(request.sourceCut!==undefined&&request.stage!=="model-passes")throw refuseDevV1("invalid","playground.stage-request-invalid",{stage:request.stage});
  if(request.sourceSnapshotDigest!==undefined&&request.stage!=="boot-components")throw refuseDevV1("invalid","playground.stage-request-invalid",{stage:request.stage});
  const {playgroundGeneratedScanV1}=await import("../../../📡️scan-feed/🚪️route/🟦️.ts");
  const scan=playgroundGeneratedScanV1(request);
  if(scan==="all"){
    const {allPlaygroundGeneratedArgumentsV1}=await import("../../../📡️scan-feed/🌐️all/🟦️.ts");
    return {generated:await allPlaygroundGeneratedArgumentsV1(request.workspace,invocation)};
  }
  if(scan==="react"){
    const {reactPlaygroundGeneratedStageV1}=await import("../../../📡️scan-feed/⚛️react/🟦️.ts");
    return {generated:await reactPlaygroundGeneratedStageV1(request.workspace,request.variant as string,request.configured as string|undefined,invocation)};
  }
  const playground = await import("../../🟦️.ts");
  const { workspace } = request, at = request as Record<string, any>;
  switch (request.stage) {
    case "catalog": return { root: await playground.ensurePlaygroundCatalogV1(workspace, requireInvocation(invocation, request.stage)) };
    case "session": return { refreshed: await playground.ensurePlaygroundSessionV1(workspace, requireInvocation(invocation, request.stage), at.variant, at.profile) };
    case "browser-support": await playground.ensureBrowserSupport(workspace, requireInvocation(invocation, request.stage), at.profile); return {};
    case "boot-components": {
      const { readDescriptorEmitterPinV1 } = await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts");
      const emitterPin = at.emitterPin === undefined ? undefined : readDescriptorEmitterPinV1(at.emitterPin);
      const { componentIds, restaged, sourceRoot } = await playground.ensureBootComponents(workspace, requireInvocation(invocation, request.stage), at.variant, at.profile, at.generated, emitterPin, at.freshLane === true, at.strategy, at.sourceSnapshotDigest);
      return { componentIds: [...componentIds], restaged, ...(sourceRoot === undefined ? {} : { sourceRoot }) };
    }
    case "model-passes": {
      const { readDescriptorEmitterPinV1 } = await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts");
      const emitterPin = at.emitterPin === undefined ? undefined : readDescriptorEmitterPinV1(at.emitterPin);
      const passes = (at.passes as readonly { selected: readonly string[]; freshLane: boolean }[]).map(pass => ({ selected: new Set(pass.selected), freshLane: pass.freshLane }));
      await playground.preparePlaygroundModelPassesV1(workspace, requireInvocation(invocation, request.stage), passes, at.profile, at.facet, at.generated, emitterPin, at.sourceCut);
      return {};
    }
    case "playground-engines": await playground.ensurePlaygroundEngines(workspace, requireInvocation(invocation, request.stage), at.variant); return {};
    case "renderer-engine": await playground.ensureRendererEngine(workspace, requireInvocation(invocation, request.stage), at.variant, at.profile, at.deferPuzzle, at.engine); return {};
  }
}

/** 📥️ Reads the request file the client wrote, admits it against the closed request schema, runs its stage and answers the result record the client reads back. */
export async function runPlaygroundStageFileV1(requestFile: string, invocation?: ScriptInvocation): Promise<Record<string, unknown>> {
  const request = JSON.parse(readFileSync(requestFile, "utf8")) as StageRequest;
  if (validateJsonSchemaSubset(schema.definitions.Request, request).length) throw refuseDevV1("invalid", "playground.stage-request-invalid", { stage: String(request?.stage) });
  const result = await runPlaygroundStageV1(request, invocation);
  return { version: 1, stage: request.stage, ...result };
}
