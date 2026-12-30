/** 🧭 Reads the utility of the addressed window, or else the shared app tool, when a gesture starts. */
import { resolveWindowInput } from "@semio-tech/framework-manifest/view-state-and-public-invocation";
import { useCallback, useMemo, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { useShellScopeOptional } from "@semio-tech/ui-react";
import { useWindowInputRegisterV1, type ActiveInputReadV1, type ActiveInputReaderV1 } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { inputBarrierForRootV1 } from "../🟦️.ts";
import { useHeldViewportInputV1 } from "./🟦️.ts";

type RegisterV1 = Readonly<{ surfaceId: string; utilityId: string | null | undefined; read?: ActiveInputReaderV1<string | null>; readTool?: ActiveInputReaderV1<string | null> }>;

/** 📖️ Tells an unwritten register (`undefined`) from an explicit clear (`null`). */
const written = (live?: ActiveInputReadV1<string | null>, published?: string | null) =>
  live && (live.generation > 0 || live.value !== null) ? live.value : published;

/** 🎚️ The window's own utility comes first, then the shared tool, then an explicit clear, then the published scene. */
export function resolveWindowUtilityV1(register: RegisterV1 | null, surfaceId: string, sceneUtility: string | null | undefined, idle: string): string {
  const own = register?.surfaceId === surfaceId ? register : null;
  const utility = written(own?.read?.(), own?.utilityId);
  const tool = written(own?.readTool?.());
  return resolveWindowInput(utility, tool) || (utility === undefined && tool === undefined ? sceneUtility : null) || idle;
}

/** ⏳️ Whether the input that decides the next gesture is still unanswered. */
export function windowUtilityPendingV1(register: RegisterV1 | null): boolean {
  const utility = register?.read?.();
  return !!utility?.pending || (!written(utility, register?.utilityId) && !!register?.readTool?.().pending);
}

export function useWindowUtilitySourceV1(surfaceId: string, sceneUtility: string | null | undefined, idle: string, scope: "window" | "window-or-tool" = "window-or-tool") {
  const source = useWindowInputRegisterV1(surfaceId);
  const register = useMemo(() => source && scope === "window" ? { ...source, readTool: undefined } : source, [source, scope]);
  const read = register?.read, readTool = register?.readTool;
  const readUtility = useCallback(() => resolveWindowUtilityV1(register, surfaceId, sceneUtility, idle), [register, surfaceId, sceneUtility, idle]);
  const subscribe = useCallback((notify: () => void) => {
    const stops = [read?.subscribe?.(notify), readTool?.subscribe?.(notify)];
    return () => { for (const stop of stops) stop?.(); };
  }, [read, readTool]);
  const activeUtility = useSyncExternalStore(subscribe, readUtility, readUtility);
  return { register, readUtility, activeUtility };
}

export function useWindowUtilityV1(host: { readonly current: HTMLElement | null }, surfaceId: string, sceneUtility: string | null | undefined, idle: string, inputScope: "window" | "window-or-tool" = "window-or-tool") {
  const scope = useShellScopeOptional();
  const { register, readUtility } = useWindowUtilitySourceV1(surfaceId, sceneUtility, idle, inputScope);
  useHeldViewportInputV1(host, null, scope?.i18n.language, inputBarrierForRootV1(scope?.rootRef ?? host), () => windowUtilityPendingV1(register));
  return readUtility;
}
