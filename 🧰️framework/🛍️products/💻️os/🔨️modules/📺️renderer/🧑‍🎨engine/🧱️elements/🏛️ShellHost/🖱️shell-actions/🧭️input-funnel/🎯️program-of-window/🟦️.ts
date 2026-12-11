import type { runShellInput } from "../🟦️.ts";
import type { ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { spawnedProgramViewStateV1, guestWindowIdV1, spawnedIdOfWindowInstanceV1, windowProgramGoneV1 } from "../../../🪟️spawned-program/🟦️.ts";
type Inputs = Parameters<typeof runShellInput>[0];
type ProgramWindowInputs = Pick<Inputs, "spawnedIdsRef" | "session" | "extraWindowInstancesRef" | "panel" | "loadedPlugins"> & Pick<Inputs["core"], "spawnedWorkspacesRef">;
export function programOfWindowV1(windowId: string, { spawnedIdsRef, session, extraWindowInstancesRef, panel, loadedPlugins, spawnedWorkspacesRef }: ProgramWindowInputs): { readonly spawnedId: string | null; readonly session: ActiveSession; readonly extraInstances: readonly { readonly id: string; readonly windowKindId: string }[]; readonly guestWindowId: string; readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null } | undefined {
    const spawnedId = spawnedIdOfWindowInstanceV1(windowId, spawnedIdsRef.current);
    if (spawnedId === null && windowProgramGoneV1(windowId, spawnedIdsRef.current)) return undefined;
    if (spawnedId === null) return { spawnedId: null, session, extraInstances: extraWindowInstancesRef.current, guestWindowId: windowId, spawnedWindows: null };
    const spawned = panel?.spawnedApps.find(candidate => candidate.id === spawnedId);
    const app = spawned ? loadedPlugins.find(candidate => candidate.handle.pluginId === spawned.pluginId)?.manifest.apps.find(candidate => candidate.id === spawned.appId) : undefined;
    const workspace = spawned ? spawnedWorkspacesRef.current.read(spawned) : undefined;
    if (!spawned || !app || !workspace) return undefined;
    const guestWindowId = guestWindowIdV1(windowId, spawnedIdsRef.current) ?? windowId;
    if (!workspace.windows.some(window => window.id === guestWindowId)) return undefined;
    return {
      spawnedId: spawned.id,
      session: { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app, workspace.activeModeId) },
      extraInstances: workspace.windows.filter(window => window.id !== window.windowKindId),
      guestWindowId,
      spawnedWindows: workspace.windows,
    };
}
