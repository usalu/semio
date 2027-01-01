import { useLayoutEffect, useMemo, useRef } from "../../../../⚛️react-port/🟦️.ts";

type Program = Readonly<{ pluginId: string; appId: string; instanceId: number }>;
type Target = Readonly<{ pluginId: string; app: { readonly id: string }; instanceId: number }>;

/** 🪪️ Commands, file pickers and tool measures expire with their editor activation and, when specified, mode. */
export function useCommandOwnerV1(program: Program | null, modeId?: string) {
  const active = useRef<symbol | null>(null);
  const { pluginId, appId, instanceId } = program ?? {};
  const activation = useMemo(() => Symbol(), [pluginId, appId, instanceId, modeId]);
  useLayoutEffect(() => {
    active.current = activation;
    return () => { active.current = null; };
  }, [activation]);
  return useMemo(() => (target?: Target | null) => active.current === activation &&
    (target === undefined || !!target && pluginId === target.pluginId && appId === target.app.id && instanceId === target.instanceId),
  [activation, pluginId, appId, instanceId]);
}
