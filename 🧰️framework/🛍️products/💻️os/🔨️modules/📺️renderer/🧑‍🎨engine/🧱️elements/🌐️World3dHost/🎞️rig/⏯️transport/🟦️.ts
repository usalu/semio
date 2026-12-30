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
  | { readonly type: "clips"; readonly clips: readonly RigClip[]; readonly previous?: readonly RigClip[] }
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

const sameSamples = (left: Float32Array, right: Float32Array): boolean =>
  left === right || (left.length === right.length && left.every((value, at) => value === right[at]));

/** 🎬 Finds an unambiguous successor when insertion or deletion changes the positional clip IDs. */
function uniqueClip(clips: readonly RigClip[], selected: RigClip): RigClip | undefined {
  let match: RigClip | undefined;
  for (const clip of clips) {
    if (clip.disabled || clip.name !== selected.name || clip.duration !== selected.duration || clip.channels.length !== selected.channels.length) continue;
    if (!clip.channels.every((channel, at) => {
      const prior = selected.channels[at]!;
      return channel.node === prior.node && channel.path === prior.path && channel.interpolation === prior.interpolation
        && channel.width === prior.width && sameSamples(channel.times, prior.times) && sameSamples(channel.values, prior.values);
    })) continue;
    if (match) return undefined;
    match = clip;
  }
  return match;
}

export function reduceRigTransport(state: RigTransport, event: RigTransportEvent): RigTransport {
  switch (event.type) {
    case "clips": {
      const playable = event.clips.filter((clip) => !clip.disabled);
      let kept = playable.find((clip) => clip.id === state.clip);
      if (!state.clip?.startsWith("animation-lineage-") && event.previous && event.previous.length !== event.clips.length) {
        const selected = event.previous.find((clip) => clip.id === state.clip && !clip.disabled);
        kept = selected && uniqueClip(event.previous, selected) && uniqueClip(playable, selected);
      }
      if (kept) {
        if (kept.id === state.clip && kept.duration === state.duration) return state;
        return { ...state, clip: kept.id, duration: kept.duration, time: clamp(state.time, kept.duration), playing: state.playing && kept.duration > 0 };
      }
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
    case "step": {
      if (state.clip === null || !Number.isSafeInteger(event.frames) || event.frames === 0) return state;
      const position = state.time / RIG_FRAME_SECONDS;
      const nearest = Math.round(position);
      const frame = Math.abs(position - nearest) < 1e-9 ? nearest : event.frames > 0 ? Math.floor(position) : Math.ceil(position);
      return { ...state, playing: false, posed: true, time: clamp((frame + event.frames) * RIG_FRAME_SECONDS, state.duration) };
    }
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
  let clips: readonly RigClip[] = [];
  const listeners = new Set<() => void>();
  return {
    get: () => state,
    send: (event) => {
      const next = reduceRigTransport(state, event.type === "clips" ? { ...event, previous: clips } : event);
      if (event.type === "clips") clips = event.clips;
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
