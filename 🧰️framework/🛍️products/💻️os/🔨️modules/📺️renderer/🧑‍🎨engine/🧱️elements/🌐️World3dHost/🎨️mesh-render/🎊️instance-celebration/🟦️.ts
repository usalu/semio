/** 🎊️ Instance celebration: the transient celebrating-instance store with its prune timer and subscription, the conic spin angle, the conic shaders and the celebrating conic material factory. */
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useLocalDocumentOwnerV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { createContext, useContext, useLayoutEffect, useMemo, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { resolveColorHexes, tokenVar } from "@semio-tech/ui-styling";
import type { WorldBrand } from "../🖌️mesh-style-palette/🟦️.ts";
import { useShellScopeOptional, CELEBRATE_STAMP_DURATION_MS, Color, DoubleSide, ShaderMaterial } from "@semio-tech/ui-react";

//#region 🔖️World3dHost
//#region WorldSceneParsing
//#region WorldMeshPaint
//#region 🎉️WorldInstanceCelebrate
type DropInstances = readonly { readonly id: string }[];
const emptyIds: ReadonlySet<string> = new Set();

/** 🎉️ Tracks completion paint and the pending catalogue drop of one mounted surface. */
export function createWorldInstanceCelebrations() {
  const stamps = new Map<string, { until: number }>();
  const listeners = new Set<() => void>();
  let snapshot = emptyIds;
  const pending = new Map<string, number>();
  let timer: number | undefined;
  let active = true;
  const publish = (notify = true) => {
    if (timer !== undefined) window.clearTimeout(timer);
    timer = undefined;
    const now = performance.now();
    let next = Infinity;
    for (const [id, until] of pending) {
      if (until <= now) pending.delete(id);
      else next = Math.min(next, until);
    }
    for (const [id, stamp] of stamps) {
      if (stamp.until <= now) {
        stamps.delete(id);
        notify = true;
      }
      else next = Math.min(next, stamp.until);
    }
    if (Number.isFinite(next)) timer = window.setTimeout(publish, Math.ceil(next - now));
    if (!notify) return;
    snapshot = stamps.size ? new Set(stamps.keys()) : emptyIds;
    for (const listener of listeners) listener();
  };
  const stamp = (ids: readonly string[], durationMs = CELEBRATE_STAMP_DURATION_MS) => {
    if (!active || !ids.length || !Number.isFinite(durationMs) || durationMs <= 0) return () => {};
    const entry = { until: performance.now() + durationMs };
    for (const id of ids) stamps.set(id, entry);
    publish();
    return () => {
      let changed = false;
      for (const id of ids) {
        if (stamps.get(id) === entry) changed = stamps.delete(id) || changed;
      }
      if (changed) publish();
    };
  };
  return {
    stamp,
    snapshot: () => snapshot,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    begin(id: string) {
      if (!active) return;
      pending.set(id, performance.now() + 30_000);
      publish(false);
    },
    observe(instances: DropInstances) {
      if (!pending.size) return;
      const now = performance.now();
      const added: string[] = [];
      for (const { id } of instances) {
        const until = pending.get(id);
        if (until === undefined) continue;
        pending.delete(id);
        if (until > now) added.push(id);
        if (!pending.size) break;
      }
      stamp(added);
    },
    mount() { active = true; },
    retire() {
      active = false;
      pending.clear();
      stamps.clear();
      publish();
    },
  };
}

export const WorldInstanceCelebrationsContext = createContext<ReturnType<typeof createWorldInstanceCelebrations> | null>(null);

/** 🪟️ Keeps a replacement window independent even when it reuses a surface and instance ids. */
export function useWorldDropCelebrations(controllerId: string, surfaceId: string) {
  const root = useShellScopeOptional()?.rootRef;
  const windowId = useContext(WindowInstanceIdContext);
  const owner = useLocalDocumentOwnerV1();
  const store = useMemo(createWorldInstanceCelebrations, [root, owner, windowId, controllerId, surfaceId]);
  useLayoutEffect(() => {
    if (owner?.active === false) return store.retire();
    store.mount();
    const release = owner?.subscribeRetirement(store.retire);
    return () => {
      release?.();
      store.retire();
    };
  }, [store, owner]);
  return store;
}

const idle = () => emptyIds;
const subscribeIdle = () => () => {};

/** 🖌️ Single and batched meshes read the same immutable snapshot for this window. */
export function useCelebratingWorldInstanceIds(): ReadonlySet<string> {
  const store = useContext(WorldInstanceCelebrationsContext);
  return useSyncExternalStore(store?.subscribe ?? subscribeIdle, store?.snapshot ?? idle, idle);
}

/** 🎉️ One spin period of the celebrate conic — matches `--celebrate-border-duration` (1.2s). */
const CELEBRATE_CONIC_SPIN_SECONDS = 1.2;

/** 🎉️ Document-timeline celebrate spin angle — phase-locked to the CSS `:root` celebrate-border-spin clock. */
export function celebrateConicAngleRadians(): number {
  const timelineTime = typeof document !== "undefined" ? document.timeline?.currentTime : null;
  const timeMs = typeof timelineTime === "number" ? timelineTime : performance.now();
  return (((timeMs / 1000) % CELEBRATE_CONIC_SPIN_SECONDS) / CELEBRATE_CONIC_SPIN_SECONDS) * Math.PI * 2;
}

export const CELEBRATE_CONIC_VERTEX_SHADER = /* glsl */ `
varying vec3 vObjectPosition;
void main() {
  vObjectPosition = position;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`;

export const CELEBRATE_CONIC_FRAGMENT_SHADER = /* glsl */ `
uniform vec3 uColorA;
uniform vec3 uColorB;
uniform vec3 uColorC;
uniform float uAngle;
uniform float uOpacity;
varying vec3 vObjectPosition;
void main() {
  float a = atan(vObjectPosition.y, vObjectPosition.x) + uAngle;
  float t = fract(a / 6.28318530718);
  vec3 color;
  if (t < 0.333333) {
    color = mix(uColorA, uColorB, t / 0.333333);
  } else if (t < 0.666667) {
    color = mix(uColorB, uColorC, (t - 0.333333) / 0.333333);
  } else {
    color = mix(uColorC, uColorA, (t - 0.666667) / 0.333333);
  }
  gl_FragColor = vec4(color, uOpacity);
}
`;

export function hexToRgb01(hex: string): [number, number, number] {
  const color = new Color(hex);
  return [color.r, color.g, color.b];
}

export function createCelebratingConicMaterial(opacity: number, brand?: WorldBrand): ShaderMaterial {
  const colors = brand ?? resolveColorHexes(["primary", "secondary", "tertiary"].map(tokenVar));
  const [a, b, c] = colors.map(hexToRgb01);
  return new ShaderMaterial({
    vertexShader: CELEBRATE_CONIC_VERTEX_SHADER,
    fragmentShader: CELEBRATE_CONIC_FRAGMENT_SHADER,
    uniforms: {
      uColorA: { value: a },
      uColorB: { value: b },
      uColorC: { value: c },
      uAngle: { value: 0 },
      uOpacity: { value: opacity },
    },
    transparent: opacity < 1,
    side: DoubleSide,
    depthWrite: opacity >= 1,
  });
}
//#endregion 🎉️WorldInstanceCelebrate
//#endregion WorldMeshPaint
//#endregion WorldSceneParsing
//#endregion 🔖️World3dHost
