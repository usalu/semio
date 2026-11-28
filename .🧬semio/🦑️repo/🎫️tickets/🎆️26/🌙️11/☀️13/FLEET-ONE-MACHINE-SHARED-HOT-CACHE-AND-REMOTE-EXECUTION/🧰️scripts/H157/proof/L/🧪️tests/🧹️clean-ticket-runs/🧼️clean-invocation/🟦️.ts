import { resolve } from "node:path";
import { createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { CleanScript } from "../../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🎮️command/🟦️.ts";

/** 🧼️ Runs the workspace clean script over a fixture workspace under an Original invocation whose custody names that workspace, as the dependency preservation retirement demands. */
export const cleanFixtureWorkspaceV1 = (workspace: string, owner: string): Promise<void> =>
  withScriptProcessEnvelope(
    createScriptProcessEnvelope({ version: 1, owner, maximumElapsedMilliseconds: 0 }, { workspaceRoot: resolve(workspace) }, Date.now()),
    async (invocation) => { await new CleanScript(workspace, workspace, invocation).run([]); },
  );
