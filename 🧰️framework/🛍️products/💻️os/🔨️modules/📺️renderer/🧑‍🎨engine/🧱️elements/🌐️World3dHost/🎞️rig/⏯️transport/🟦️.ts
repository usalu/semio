/** ⏯️ The playback clock of one surface: clip, play and pause, time, speed, loop and the glTF camera looked through.
 * Nothing starts by itself. `posed` says whether the clip is applied; stopping returns to the rest pose.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}.
 */
import { type RigClip } from "../🧬️lane/🟦️.ts";

export const RIG_SPEEDS = [0.25, 0.5, 1, 1.5, 2] as const;
export const RIG_FRAME_SECONDS = 1 / 30;
const LONGEST_TICK_SECONDS = 0.25;

export type RigTransport = {
  readonly clip: string | null;
  readonly duration: number;
  readonly time: number;
  readonly playing: boolean;
  readonly posed: boolean;
  readonly speed: number;
  readonly loop: boolean;
  readonly camera: string | null;
};

export type RigTransportEvent =
  | { readonly type: "clips"; readonly clips: readonly RigClip[] }
  | { readonly type: "select"; readonly clip: RigClip }
  | { readonly type: "toggle" | "stop" }
  | { readonly type: "seek"; readonly time: number }
  | { readonly type: "step"; readonly frames: number }
  | { readonly type: "advance"; readonly seconds: number }
  | { readonly type: "speed"; readonly speed: number }
  | { readonly type: "loop"; readonly loop: boolean }
  | { readonly type: "camera"; readonly camera: string | null };

export const RIG_TRANSPORT_REST: RigTransport = { clip: null, duration: 0, time: 0, playing: false, posed: false, speed: 1, loop: true, camera: null };

const clamp = (value: number, high: number): number => Math.min(Math.max(value, 0), high);

export function reduceRigTransport(state: RigTransport, event: RigTransportEvent): RigTransport {
  switch (event.type) {
    case "clips": {
      const playable = event.clips.filter((clip) => !clip.disabled);
      const kept = playable.find((clip) => clip.id === state.clip);
      if (kept) return kept.duration === state.duration ? state : { ...state, duration: kept.duration, time: clamp(state.time, kept.duration), playing: state.playing && kept.duration > 0 };
      return { ...state, clip: playable[0]?.id ?? null, duration: playable[0]?.duration ?? 0, time: 0, playing: false, posed: false };
    }
    case "select":
      return event.clip.disabled ? state : { ...state, clip: event.clip.id, duration: event.clip.duration, time: 0, playing: state.playing && event.clip.duration > 0, posed: state.posed || state.playing };
    case "toggle":
      if (state.clip === null) return state;
      if (state.playing) return { ...state, playing: false };
      return { ...state, playing: state.duration > 0, posed: true, time: state.time >= state.duration ? 0 : state.time };
    case "stop":
      return { ...state, playing: false, posed: false, time: 0 };
    case "seek":
      return state.clip === null || !Number.isFinite(event.time) ? state : { ...state, posed: true, time: clamp(event.time, state.duration) };
    case "step":
      return state.clip === null ? state : { ...state, playing: false, posed: true, time: clamp((Math.round(state.time / RIG_FRAME_SECONDS) + event.frames) * RIG_FRAME_SECONDS, state.duration) };
    case "advance": {
      if (!state.playing) return state;
      const time = state.time + clamp(event.seconds, LONGEST_TICK_SECONDS) * state.speed;
      if (time < state.duration) return { ...state, time };
      return state.loop ? { ...state, time: time % state.duration } : { ...state, time: state.duration, playing: false };
    }
    case "speed":
      return event.speed > 0 && Number.isFinite(event.speed) ? { ...state, speed: event.speed } : state;
    case "loop":
      return { ...state, loop: event.loop };
    case "camera":
      return { ...state, camera: event.camera };
  }
}

export type RigTransportStore = {
  readonly get: () => RigTransport;
  readonly send: (event: RigTransportEvent) => void;
  readonly subscribe: (listener: () => void) => () => void;
};

export function createRigTransportStore(): RigTransportStore {
  let state = RIG_TRANSPORT_REST;
  const listeners = new Set<() => void>();
  return {
    get: () => state,
    send: (event) => {
      const next = reduceRigTransport(state, event);
      if (next === state) return;
      state = next;
      for (const listener of listeners) listener();
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}
