import type { ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { sessionWindowInstances } from "../../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { spawnedWindowInstanceIdV1, windowUtilitiesV1 } from "../../../🪟️spawned-program/🟦️.ts";

type Instance = Readonly<{ id: string; windowKindId: string }>;
type Window = Instance & Readonly<{ bodyKey: string }>;
type ProgramInputs = Readonly<{
  session: ActiveSession;
  spawnedId: string | null;
  extraInstances: readonly Instance[];
  spawnedWindows: readonly Window[] | null;
  mountedWindowIds: ReadonlySet<string>;
}>;

/** 🪟️ Only mounted instances of the addressed program may appear in an input view. */
export function mountedProgramV1({ session, spawnedId, extraInstances, spawnedWindows, mountedWindowIds }: ProgramInputs) {
  const declared = spawnedId === null ? sessionWindowInstances(session.app, extraInstances) : spawnedWindows ?? [];
  const hostId = (id: string) => spawnedId === null ? id : spawnedWindowInstanceIdV1(spawnedId, id);
  const windows = declared.filter(window => mountedWindowIds.has(hostId(window.id)));
  return { session, spawnedId, windows, hostId, extraInstances: windows.filter(window => window.id !== window.windowKindId) };
}

export type MountedProgramV1 = ReturnType<typeof mountedProgramV1>;

/** 🎯 Match the full host ID before translating a primary or spawned pane into guest coordinates. */
export function programOfWindowV1(windowId: string, program: MountedProgramV1) {
  const guestWindowId = presentWindowIdV1(windowId, program.windows, undefined, program.hostId);
  return guestWindowId === undefined ? undefined : { ...program, guestWindowId };
}

/** 🧩 Keep explicit clears and exclude dormant panes and other programs with the same window names. */
export function programUtilitiesV1(program: MountedProgramV1, utilities: Readonly<Record<string, string | null>>) {
  return windowUtilitiesV1(program.spawnedId, program.windows, utilities);
}

/** 🪪 Explicit window addresses expire on close, even if a different pane now has focus. */
export function presentWindowIdV1(named: string | undefined, open: readonly Readonly<{ id: string }>[], focused: string | undefined, hostId: (id: string) => string = id => id) {
  const requested = named ?? focused;
  return open.find(window => hostId(window.id) === requested)?.id;
}
