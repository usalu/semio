/** 🧬️ The rig lane (`rigJson`) read and checked: nodes, skins, bindings, clips, lights and cameras. Reading never throws; what
 * is inconsistent is dropped or disabled and reported as a problem.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; pinned by `🧫️fixtures/🎞️rig.json`.
 */
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { decodeWorldBase64 } from "../../🎨️mesh-render/📦️mesh-body/🟦️.ts";

export type RigPath = "translation" | "rotation" | "scale" | "weights";
export type RigInterpolation = "LINEAR" | "STEP" | "CUBICSPLINE";

export type RigNode = { readonly id: string; readonly parent: number; readonly translation: readonly number[]; readonly rotation: readonly number[]; readonly scale: readonly number[]; readonly weights: readonly number[] };
export type RigChannel = { readonly node: number; readonly path: RigPath; readonly interpolation: RigInterpolation; readonly width: number; readonly times: Float32Array; readonly values: Float32Array };
export type RigClip = { readonly id: string; readonly name: string; readonly duration: number; readonly channels: readonly RigChannel[]; readonly disabled: RigProblemCode | null };
export type RigSkin = { readonly joints: readonly number[]; readonly inverseBind: Float32Array };
export type RigBinding = { readonly instance: string; readonly node: number; readonly skin: number };
export type RigInstanceOffset = { readonly node: number; readonly matrix: readonly number[] };
export type RigLight = { readonly node: number; readonly type: "directional" | "point" | "spot"; readonly color: readonly number[]; readonly intensity: number; readonly range: number | null; readonly innerConeAngle: number; readonly outerConeAngle: number };
export type RigCamera = { readonly node: number; readonly id: string; readonly name: string; readonly type: "perspective" | "orthographic"; readonly yfov: number; readonly aspectRatio: number | null; readonly znear: number; readonly zfar: number | null; readonly xmag: number; readonly ymag: number };

export type RigVariant = { readonly name: string; readonly materials: ReadonlyMap<string, Readonly<Record<string, unknown>>> };

export type RigLane = {
  readonly nodes: readonly RigNode[];
  /** 🪜️ Node indices with every parent before its children. */
  readonly order: readonly number[];
  readonly frame: readonly number[];
  readonly skins: readonly (RigSkin | null)[];
  readonly bindings: readonly RigBinding[];
  readonly instanceOffsets: ReadonlyMap<string, RigInstanceOffset>;
  readonly invalidInstanceOffsets: ReadonlySet<string>;
  readonly clips: readonly RigClip[];
  readonly lights: readonly RigLight[];
  readonly cameras: readonly RigCamera[];
  readonly variants: ReadonlyMap<string, RigVariant>;
  readonly animatedNodes: ReadonlySet<string>;
  readonly skinnedInstances: ReadonlySet<string>;
};

export type RigProblemCode = "lane" | "hierarchy" | "node" | "data" | "length" | "times" | "skin" | "skin-limit" | "light" | "camera";
export type RigProblem = { readonly code: RigProblemCode; readonly subject: string };
export type RigReading = { readonly lane: RigLane | null; readonly problems: readonly RigProblem[] };

const MESSAGES: Readonly<Record<RigProblemCode, Readonly<Record<"en" | "de", string>>>> = {
  lane: { en: "The animation data cannot be read.", de: "Die Animationsdaten sind nicht lesbar." },
  hierarchy: { en: "The node hierarchy is broken (cycle or missing parent).", de: "Die Knotenhierarchie ist defekt (Zyklus oder fehlender Elternknoten)." },
  node: { en: "A channel refers to a missing or broken node.", de: "Ein Kanal verweist auf einen fehlenden oder defekten Knoten." },
  data: { en: "Keyframe data cannot be decoded.", de: "Keyframe-Daten sind nicht dekodierbar." },
  length: { en: "Keyframe data has the wrong length.", de: "Keyframe-Daten haben die falsche Länge." },
  times: { en: "Keyframe times are not increasing.", de: "Keyframe-Zeiten sind nicht aufsteigend." },
  skin: { en: "A skin is inconsistent and is not applied.", de: "Eine Haut ist inkonsistent und wird nicht angewendet." },
  "skin-limit": { en: "The graphics device cannot animate every skin in this view. You can still edit and export the model.", de: "Das Grafikgerät kann nicht alle Skins in dieser Ansicht animieren. Sie können das Modell weiterhin bearbeiten und exportieren." },
  light: { en: "A light is inconsistent and is not shown.", de: "Ein Licht ist inkonsistent und wird nicht angezeigt." },
  camera: { en: "A camera is inconsistent and is not offered.", de: "Eine Kamera ist inkonsistent und wird nicht angeboten." },
};

export function rigProblemMessage(code: RigProblemCode, locale: string): string {
  return localizedLabelTextV1(MESSAGES[code], locale);
}

export const RIG_FRAME: readonly number[] = [1, 0, 0, 0, 0, 0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 1];
const WIDTHS = { translation: 3, rotation: 4, scale: 3 } as const;

type Unknown = Readonly<Record<string, unknown>>;
const record = (value: unknown): Unknown => (typeof value === "object" && value !== null && !Array.isArray(value) ? (value as Unknown) : {});
const list = (value: unknown): readonly unknown[] => (Array.isArray(value) ? value : []);
const text = (value: unknown, fallback: string): string => (typeof value === "string" ? value : fallback);
const finite = (value: unknown, fallback: number): number => (typeof value === "number" && Number.isFinite(value) ? value : fallback);
const optional = (value: unknown): number | null => (typeof value === "number" && Number.isFinite(value) ? value : null);
const index = (value: unknown, count: number): number | null => (typeof value === "number" && Number.isInteger(value) && value >= 0 && value < count ? value : null);
const tuple = (value: unknown, fallback: readonly number[]): readonly number[] => {
  const items = list(value);
  return items.length === fallback.length && items.every((item) => typeof item === "number" && Number.isFinite(item)) ? (items as number[]) : fallback;
};

type FloatDecoder = (base64: string) => Float32Array | null;

function floats(value: unknown, decode: FloatDecoder): Float32Array | null {
  const encoded = record(value).f32;
  return typeof encoded === "string" ? decode(encoded) : null;
}

function decodeFloats(encoded: string): Float32Array | null {
  try {
    const bytes = decodeWorldBase64(encoded);
    if (bytes.byteLength % 4) return null;
    const out = new Float32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4);
    return out.every(Number.isFinite) ? out : null;
  } catch {
    return null;
  }
}

function hierarchy(nodes: RigNode[]): { readonly order: number[]; readonly broken: ReadonlySet<number> } {
  const broken = new Set<number>();
  const state = new Uint8Array(nodes.length);
  for (let start = 0; start < nodes.length; start += 1) {
    const path: number[] = [];
    let at = start;
    while (at >= 0 && state[at] === 0) {
      state[at] = 1;
      path.push(at);
      at = nodes[at]!.parent;
    }
    if (at >= 0 && state[at] === 1) {
      for (const member of path.slice(path.indexOf(at))) {
        broken.add(member);
        nodes[member] = { ...nodes[member]!, parent: -1 };
      }
    }
    for (const member of path) state[member] = 2;
  }
  return { order: topological(nodes), broken };
}

function topological(nodes: readonly RigNode[]): number[] {
  const children: number[][] = nodes.map(() => []);
  const order: number[] = [];
  nodes.forEach((node, at) => (node.parent < 0 ? order.push(at) : children[node.parent]!.push(at)));
  for (let at = 0; at < order.length; at += 1) for (const child of children[order[at]!]!) order.push(child);
  return order;
}

function channel(source: Unknown, nodes: readonly RigNode[], broken: ReadonlySet<number>, decode: FloatDecoder): RigChannel | RigProblemCode {
  const node = index(source.node, nodes.length);
  if (node === null || broken.has(node)) return "node";
  const path = source.path as RigPath;
  const interpolation = source.interpolation as RigInterpolation;
  if (!["translation", "rotation", "scale", "weights"].includes(path) || !["LINEAR", "STEP", "CUBICSPLINE"].includes(interpolation)) return "data";
  const times = floats(source.times, decode);
  const values = floats(source.values, decode);
  if (!times || !values) return "data";
  const width = path === "weights" ? nodes[node]!.weights.length : WIDTHS[path];
  if (times.length === 0 || width === 0 || values.length !== times.length * width * (interpolation === "CUBICSPLINE" ? 3 : 1)) return "length";
  if (times[0]! < 0 || times.some((time, at) => at > 0 && time <= times[at - 1]!)) return "times";
  return { node, path, interpolation, width, times, values };
}

function read(source: Unknown, decode: FloatDecoder): RigReading {
  const problems: RigProblem[] = [];
  const report = (code: RigProblemCode, subject: string) => problems.push({ code, subject });
  if (!Array.isArray(source.nodes)) return { lane: null, problems: [{ code: "lane", subject: "nodes" }] };
  const count = source.nodes.length;
  const missing = new Set<number>();
  const nodes: RigNode[] = source.nodes.map((raw, at) => {
    const node = record(raw);
    const parent = node.parent === -1 ? -1 : index(node.parent, count);
    if (parent === null) {
      missing.add(at);
      report("hierarchy", `node-${at}`);
    }
    return {
      id: text(node.id, `node-${at}`),
      parent: parent ?? -1,
      translation: tuple(node.translation, [0, 0, 0]),
      rotation: tuple(node.rotation, [0, 0, 0, 1]),
      scale: tuple(node.scale, [1, 1, 1]),
      weights: list(node.weights).map((weight) => finite(weight, 0)),
    };
  });
  const { order, broken: cyclic } = hierarchy(nodes);
  for (const at of cyclic) report("hierarchy", nodes[at]!.id);
  const broken = new Set([...missing, ...cyclic]);
  for (const at of order) if (nodes[at]!.parent >= 0 && broken.has(nodes[at]!.parent)) broken.add(at);
  const skins = list(source.skins).map((raw, at) => {
    const skin = record(raw);
    const joints = list(skin.joints).map((joint) => index(joint, count));
    const inverseBind = floats(skin.inverseBind, decode);
    if (joints.length === 0 || joints.some((joint) => joint === null || broken.has(joint)) || !inverseBind || inverseBind.length !== joints.length * 16) {
      report("skin", `skin-${at}`);
      return null;
    }
    return { joints: joints as number[], inverseBind };
  });
  const bindings = list(source.bindings).flatMap((raw) => {
    const binding = record(raw);
    const node = index(binding.node, count);
    const skin = index(binding.skin, skins.length);
    return typeof binding.instance === "string" && node !== null && skin !== null && skins[skin] ? [{ instance: binding.instance, node, skin }] : [];
  });
  const instanceOffsets = new Map<string, RigInstanceOffset>();
  const invalidInstanceOffsets = new Set<string>();
  const bindingNodes = new Map(bindings.map(binding => [binding.instance, binding.node]));
  if (source.instanceOffsets !== undefined && !Array.isArray(source.instanceOffsets)) report("data", "instanceOffsets");
  for (const raw of list(source.instanceOffsets)) {
    const offset = record(raw), node = index(offset.node, count), matrix = list(offset.matrix);
    const instance = typeof offset.instance === "string" ? offset.instance : "";
    if (!instance || node === null || broken.has(node) || (bindingNodes.has(instance) && bindingNodes.get(instance) !== node) || matrix.length !== 16 || !matrix.every(value => typeof value === "number" && Number.isFinite(value))) {
      report("data", instance || "instanceOffsets");
      if (instance) { invalidInstanceOffsets.add(instance); instanceOffsets.delete(instance); }
      continue;
    }
    if (invalidInstanceOffsets.has(instance) || instanceOffsets.has(instance)) {
      report("data", instance); invalidInstanceOffsets.add(instance); instanceOffsets.delete(instance); continue;
    }
    instanceOffsets.set(instance, { node, matrix: matrix as number[] });
  }
  const clips = list(source.clips).map((raw, at): RigClip => {
    const clip = record(raw);
    const id = text(clip.id, `animation-${at}`);
    const read = list(clip.channels).map((item) => channel(record(item), nodes, broken, decode));
    const fault = read.find((item): item is RigProblemCode => typeof item === "string") ?? (read.length === 0 ? "length" : null);
    if (fault) report(fault, id);
    const channels = fault ? [] : (read as RigChannel[]);
    return { id, name: text(clip.name, ""), channels, duration: channels.reduce((longest, item) => Math.max(longest, item.times[item.times.length - 1]!), 0), disabled: fault };
  });
  const lights = list(source.lights).flatMap((raw, at): RigLight[] => {
    const light = record(raw);
    const node = index(light.node, count);
    const type = light.type as RigLight["type"];
    if (node === null || !["directional", "point", "spot"].includes(type)) {
      report("light", `light-${at}`);
      return [];
    }
    return [{ node, type, color: tuple(light.color, [1, 1, 1]), intensity: Math.max(finite(light.intensity, 1), 0), range: optional(light.range), innerConeAngle: finite(light.innerConeAngle, 0), outerConeAngle: finite(light.outerConeAngle, Math.PI / 4) }];
  });
  const cameras = list(source.cameras).flatMap((raw, at): RigCamera[] => {
    const camera = record(raw);
    const node = index(camera.node, count);
    const type = camera.type as RigCamera["type"];
    const yfov = finite(camera.yfov, 0.7);
    const xmag = finite(camera.xmag, 1);
    const ymag = finite(camera.ymag, 1);
    const znear = finite(camera.znear, 0.1);
    const zfar = optional(camera.zfar);
    const usable = type === "perspective" ? yfov > 0 && yfov < Math.PI && znear > 0 && (zfar === null || zfar > znear) : type === "orthographic" && xmag !== 0 && ymag !== 0 && zfar !== null && zfar > znear;
    if (node === null || !usable) {
      report("camera", `camera-${at}`);
      return [];
    }
    return [{ node, id: text(camera.id, `camera-${at}`), name: text(camera.name, ""), type, yfov, aspectRatio: optional(camera.aspectRatio), znear, zfar, xmag, ymag }];
  });
  const variants = new Map<string, RigVariant>();
  list(source.variants).forEach((raw, at) => {
    const variant = record(raw);
    if (typeof variant.name !== "string") return;
    const materials = new Map(list(variant.materials).flatMap((item) => {
      const entry = record(item);
      return typeof entry.meshId === "string" && Object.keys(record(entry.material)).length > 0 ? [[entry.meshId, record(entry.material)] as const] : [];
    }));
    variants.set(`variant-${at}`, { name: variant.name, materials });
  });
  const moving = new Set<number>();
  for (const clip of clips) for (const channel of clip.channels) if (channel.path !== "weights") moving.add(channel.node);
  if (moving.size > 0) for (const at of order) if (moving.has(nodes[at]!.parent)) moving.add(at);
  const animatedNodes = new Set([...moving].map(at => nodes[at]!.id));
  const skinnedInstances = new Set(bindings.map(binding => binding.instance));
  return { lane: { variants, animatedNodes, skinnedInstances, nodes, order, frame: tuple(source.frame, RIG_FRAME), skins, bindings, instanceOffsets, invalidInstanceOffsets, clips, lights, cameras }, problems };
}

const EMPTY_RIG: RigReading = { lane: null, problems: [] };

function readRig(json: string | null | undefined, decode: FloatDecoder): RigReading {
  if (!json) return EMPTY_RIG;
  try {
    return read(record(JSON.parse(json) as unknown), decode);
  } catch {
    return { lane: null, problems: [{ code: "lane", subject: "rigJson" }] };
  }
}

/** 📖️ The rig of one scene, `null` without a lane or when the lane is not readable at all. */
export function readRigLane(json: string | null | undefined): RigReading {
  return readRig(json, decodeFloats);
}

const REUSED_SAMPLE_CHARACTERS = 8 * 1024 * 1024;
const REUSED_SAMPLE_ENTRIES = 2048;

/** 🧠️ Reuses immutable samples from the preceding reading in one viewport, within a bounded key budget. */
export function createRigLaneReader(): (json: string | null | undefined) => RigReading {
  let previous = new Map<string, Float32Array>();
  return json => {
    const current = new Map<string, Float32Array>();
    let characters = 0;
    const reading = readRig(json, encoded => {
      if (encoded.length > REUSED_SAMPLE_CHARACTERS) return decodeFloats(encoded);
      const kept = current.get(encoded);
      if (kept) return kept;
      const decoded = previous.get(encoded) ?? decodeFloats(encoded);
      if (decoded && current.size < REUSED_SAMPLE_ENTRIES && characters + encoded.length <= REUSED_SAMPLE_CHARACTERS) {
        current.set(encoded, decoded);
        characters += encoded.length;
      }
      return decoded;
    });
    if (!reading.lane) current.clear();
    previous = current;
    return reading;
  };
}
