/** 🧰️ Test builders: a rig lane and the equal glTF document from the language-neutral fixture, and a lane from a `.glb` as
 * the model lane publishes it. */
import { RIG_FRAME } from "../🧬️lane/🟦️.ts";

type Numbers = readonly number[];
type Channel = { readonly node: number; readonly path: string; readonly interpolation: string; readonly times: Numbers | { readonly f32: string }; readonly values: Numbers | { readonly f32: string } };
export type Fixture = { readonly nodes: readonly { readonly parent: number; readonly translation: Numbers; readonly rotation: Numbers; readonly scale: Numbers; readonly weights: Numbers }[]; readonly clips: readonly { readonly id: string; readonly name: string; readonly channels: readonly Channel[] }[] };

export const base64 = (values: ArrayLike<number>): string => Buffer.from(Float32Array.from(values).buffer).toString("base64");
const buffer = (value: Channel["times"]) => (Array.isArray(value) ? { f32: base64(value) } : value);

export function laneOf(fixture: Fixture): Record<string, any> {
  return {
    nodes: fixture.nodes.map((node, at) => ({ id: `node-${at}`, ...node })),
    frame: RIG_FRAME,
    skins: [],
    bindings: [],
    clips: fixture.clips.map((clip) => ({ ...clip, duration: 0, channels: clip.channels.map((channel) => ({ ...channel, times: buffer(channel.times), values: buffer(channel.values) })) })),
    lights: [],
    cameras: [],
  };
}

/** 📄️ The fixture as glTF JSON with one embedded buffer; node `meshNode` carries a skinned triangle with its morph targets. */
export function gltfOf(fixture: Fixture, meshNode: number, joints: Numbers) {
  const chunks: Buffer[] = [];
  const accessors: object[] = [];
  const views: object[] = [];
  let offset = 0;
  const accessor = (data: Float32Array | Uint16Array, type: string, width: number) => {
    const bytes = Buffer.from(data.buffer);
    const padded = Buffer.alloc(Math.ceil(bytes.length / 4) * 4);
    bytes.copy(padded);
    views.push({ buffer: 0, byteOffset: offset, byteLength: bytes.length });
    offset += padded.length;
    chunks.push(padded);
    const min = Array.from({ length: width }, (_u, axis) => Math.min(...Array.from(data).filter((_v, at) => at % width === axis)));
    const max = Array.from({ length: width }, (_u, axis) => Math.max(...Array.from(data).filter((_v, at) => at % width === axis)));
    accessors.push({ bufferView: views.length - 1, componentType: data instanceof Uint16Array ? 5123 : 5126, count: data.length / width, type, min, max });
    return accessors.length - 1;
  };
  const positions = [0.5, 0, 0, 0, 1.5, 0, 0, 0, 2.5];
  const influences = [0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0];
  const shares = [0.75, 0.25, 0, 0, 1, 0, 0, 0, 0.5, 0.5, 0, 0];
  const targets = fixture.nodes[meshNode]!.weights.map((_weight, target) => ({ POSITION: accessor(Float32Array.from(positions, (value) => value * (target + 1) * 0.1), "VEC3", 3) }));
  const attributes = { POSITION: accessor(Float32Array.from(positions), "VEC3", 3), JOINTS_0: accessor(Uint16Array.from(influences), "VEC4", 4), WEIGHTS_0: accessor(Float32Array.from(shares), "VEC4", 4) };
  const inverse = joints.flatMap((_joint, slot) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -slot, -2 * slot, 0, 1]);
  const inverseAccessor = accessor(Float32Array.from(inverse), "MAT4", 16);
  const TYPES: Record<string, [string, number]> = { translation: ["VEC3", 3], rotation: ["VEC4", 4], scale: ["VEC3", 3], weights: ["SCALAR", 1] };
  const animations = fixture.clips.map((clip) => {
    const samplers = clip.channels.map((channel) => ({ input: accessor(Float32Array.from(channel.times as Numbers), "SCALAR", 1), output: accessor(Float32Array.from(channel.values as Numbers), ...TYPES[channel.path]!), interpolation: channel.interpolation }));
    return { name: clip.name, samplers, channels: clip.channels.map((channel, sampler) => ({ sampler, target: { node: channel.node, path: channel.path } })) };
  });
  const nodes = fixture.nodes.map((node, at) => ({
    name: `node-${at}`,
    translation: node.translation,
    rotation: node.rotation,
    scale: node.scale,
    children: fixture.nodes.flatMap((child, index) => (child.parent === at ? [index] : [])),
    ...(at === meshNode ? { mesh: 0, skin: 0, weights: node.weights } : {}),
  })).map((node) => (node.children.length ? node : (({ children: _none, ...rest }) => rest)(node)));
  const data = Buffer.concat(chunks);
  const json = {
    asset: { version: "2.0" },
    scene: 0,
    scenes: [{ nodes: fixture.nodes.flatMap((node, at) => (node.parent < 0 ? [at] : [])) }],
    nodes,
    meshes: [{ primitives: [{ attributes, targets }] }],
    skins: [{ joints, inverseBindMatrices: inverseAccessor }],
    animations,
    accessors,
    bufferViews: views,
    buffers: [{ byteLength: data.length, uri: `data:application/octet-stream;base64,${data.toString("base64")}` }],
  };
  return { json: JSON.stringify(json), inverse };
}

const COMPONENTS: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };

/** 📦️ The rig lane of a `.glb` with float or normalized integer keys, and the file's bytes for the oracle. */
export function laneOfGlb(bytes: Uint8Array): Record<string, any> {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const jsonLength = view.getUint32(12, true);
  const json = JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + jsonLength)));
  const binary = bytes.byteOffset + 20 + jsonLength + 8;
  const floats = (index: number): number[] => {
    const accessor = json.accessors[index];
    const source = json.bufferViews[accessor.bufferView];
    const size = { 5120: 1, 5121: 1, 5122: 2, 5123: 2, 5126: 4 }[accessor.componentType as 5126];
    const width = COMPONENTS[accessor.type]!;
    const data = new DataView(bytes.buffer, binary + (source.byteOffset ?? 0) + (accessor.byteOffset ?? 0));
    const read = (at: number) =>
      accessor.componentType === 5126 ? data.getFloat32(at, true)
      : accessor.componentType === 5123 ? data.getUint16(at, true) / 65535
      : accessor.componentType === 5122 ? Math.max(data.getInt16(at, true) / 32767, -1)
      : accessor.componentType === 5121 ? data.getUint8(at) / 255 : Math.max(data.getInt8(at) / 127, -1);
    return Array.from({ length: accessor.count * width }, (_u, at) => read(Math.floor(at / width) * (source.byteStride ?? size * width) + (at % width) * size));
  };
  const nodes = json.nodes.map((node: any, at: number) => ({
    id: `node-${at}`,
    parent: json.nodes.findIndex((other: any) => other.children?.includes(at)),
    translation: node.translation ?? [0, 0, 0],
    rotation: node.rotation ?? [0, 0, 0, 1],
    scale: node.scale ?? [1, 1, 1],
    weights: node.weights ?? (node.mesh === undefined ? [] : (json.meshes[node.mesh].weights ?? (json.meshes[node.mesh].primitives[0].targets ?? []).map(() => 0))),
  }));
  return {
    nodes,
    frame: RIG_FRAME,
    skins: (json.skins ?? []).map((skin: any) => ({ joints: skin.joints, inverseBind: { f32: base64(floats(skin.inverseBindMatrices)) } })),
    bindings: json.nodes.flatMap((node: any, at: number) => (node.skin === undefined ? [] : json.meshes[node.mesh].primitives.map((_p: unknown, primitive: number) => ({ instance: `node-${at}-${primitive}`, node: at, skin: node.skin })))),
    clips: (json.animations ?? []).map((animation: any, at: number) => ({
      id: `animation-${at}`,
      name: animation.name ?? "",
      channels: animation.channels.map((channel: any) => {
        const sampler = animation.samplers[channel.sampler];
        return { node: channel.target.node, path: channel.target.path, interpolation: sampler.interpolation ?? "LINEAR", times: { f32: base64(floats(sampler.input)) }, values: { f32: base64(floats(sampler.output)) } };
      }),
    })),
    lights: json.nodes.flatMap((node: any, at: number) => {
      const light = json.extensions?.KHR_lights_punctual?.lights[node.extensions?.KHR_lights_punctual?.light];
      return light ? [{ node: at, type: light.type, color: light.color ?? [1, 1, 1], intensity: light.intensity ?? 1, range: light.range ?? null, innerConeAngle: light.spot?.innerConeAngle ?? 0, outerConeAngle: light.spot?.outerConeAngle ?? Math.PI / 4 }] : [];
    }),
    cameras: json.nodes.flatMap((node: any, at: number) => {
      const camera = json.cameras?.[node.camera];
      if (!camera) return [];
      const projection = camera[camera.type];
      return [{ node: at, id: `camera-${node.camera}`, name: camera.name ?? "", type: camera.type, yfov: projection.yfov, aspectRatio: projection.aspectRatio ?? null, znear: projection.znear, zfar: projection.zfar ?? null, xmag: projection.xmag, ymag: projection.ymag }];
    }),
  };
}
