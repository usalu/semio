/** 🎭️ Applies a rig to the drawn three.js scene, right before each draw and without React: node transforms, skinning on
 * the GPU, morph weights, the file's lights, the view through one of its cameras and a hidden gumball while playing.
 * Everything it changes is put back on release; a stopped clip leaves the exact rest matrices.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🎭️stage`.
 */
import { setWorldCameraOwned } from "../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";
import type { Bone, BufferGeometry, DirectionalLight, Group, Matrix4, Mesh, Object3D, PointLight, Skeleton, SkinnedMesh, SpotLight } from "@semio-tech/ui-react";
import { type RigLane, type RigLight } from "../🧬️lane/🟦️.ts";
import { createRigPose, poseRig, rigEmptyBox, rigGrowBox, rigJointBoxes, rigMultiply, type RigBox } from "../🦴️pose/🟦️.ts";
import { type RigTransport } from "../⏯️transport/🟦️.ts";
import { rigFrustum } from "../📷️view/🟦️.ts";
import { markWorldDeformed } from "../../🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";

/** 🧰️ The three.js constructors the stage builds with, handed in by the host. */
export type RigKit = {
  readonly Bone: typeof Bone;
  readonly Skeleton: typeof Skeleton;
  readonly SkinnedMesh: typeof SkinnedMesh;
  readonly DirectionalLight: typeof DirectionalLight;
  readonly PointLight: typeof PointLight;
  readonly SpotLight: typeof SpotLight;
  readonly Matrix4: typeof Matrix4;
  readonly BufferGeometry: typeof BufferGeometry;
};

type Controls = { enabled: boolean };
type Camera = Object3D & { fov?: number; near: number; far: number; zoom: number; aspect?: number; isPerspectiveCamera?: boolean; isOrthographicCamera?: boolean; projectionMatrix: Matrix4; projectionMatrixInverse: Matrix4; updateProjectionMatrix: () => void };

export type RigView = { readonly scene: Object3D; readonly camera: Object3D; readonly controls: unknown; readonly size: { readonly width: number; readonly height: number }; readonly invalidate: () => void };

type Deformed = { readonly source: BufferGeometry; readonly posed: BufferGeometry; readonly boxes: RigBox[] | null; readonly rest: RigBox; readonly reach: readonly number[]; skin: number | null; skeleton: Skeleton | null };
type Skinnable = Mesh & { isSkinnedMesh?: boolean; skeleton?: Skeleton; bindMatrix?: Matrix4; bindMatrixInverse?: Matrix4; getVertexPosition: unknown; applyBoneTransform?: unknown; boundingBox?: unknown; morphTargetInfluences?: number[] };

const noRaycast = () => {};

type Watched = { addEventListener: (type: string, listener: () => void) => void; removeEventListener: (type: string, listener: () => void) => void };
const HIERARCHY_EVENTS = ["childadded", "childremoved"] as const;

/** 🗃️ The instance roots under `group`, walked again only when a container below it gains or loses a child. */
function instanceIndex(group: Object3D) {
  const containers = new Set<Watched>();
  let roots: (readonly [Object3D, string])[] | null = null;
  const stale = () => {
    roots = null;
  };
  const walk = (object: Object3D, found: (readonly [Object3D, string])[]) => {
    const id = object.userData.world3dInstanceId as unknown;
    if (typeof id === "string") return void found.push([object, id]);
    if (object.children.length === 0 && (object as { isMesh?: boolean }).isMesh) return;
    const container = object as unknown as Watched;
    containers.add(container);
    for (const type of HIERARCHY_EVENTS) container.addEventListener(type, stale);
    for (const child of object.children) walk(child, found);
  };
  const forget = () => {
    for (const container of containers) for (const type of HIERARCHY_EVENTS) container.removeEventListener(type, stale);
    containers.clear();
  };
  return {
    get current(): readonly (readonly [Object3D, string])[] {
      if (roots) return roots;
      forget();
      walk(group, (roots = []));
      return roots;
    },
    release: forget,
  };
}

function holdsHandle(object: Object3D, depth: number): boolean {
  return typeof object.userData.gumballHandleKind === "string" || (depth > 0 && object.children.some((child) => holdsHandle(child, depth - 1)));
}

function box(geometry: BufferGeometry): RigBox {
  const position = geometry.getAttribute("position");
  const out = rigEmptyBox();
  for (let vertex = 0; vertex < position.count; vertex += 1) {
    for (let axis = 0; axis < 3; axis += 1) {
      const value = position.getComponent(vertex, axis);
      out[axis] = Math.min(out[axis]!, value);
      out[axis + 3] = Math.max(out[axis + 3]!, value);
    }
  }
  return out;
}

type Measured = { readonly rest: RigBox; readonly reach: readonly number[]; readonly joints: Map<number, RigBox[]> };
const MEASURED = new WeakMap<BufferGeometry, Measured>();

/** 📏️ What a source geometry is measured for, once however many instances share it. */
function measure(source: BufferGeometry): Measured {
  let known = MEASURED.get(source);
  if (!known) MEASURED.set(source, (known = { rest: box(source), reach: reach(source), joints: new Map() }));
  return known;
}

const reach = (geometry: BufferGeometry): number[] => (geometry.morphAttributes.position ?? []).map((target) => {
  let most = 0;
  for (let at = 0; at < target.array.length; at += 1) most = Math.max(most, Math.abs(target.array[at]!));
  return most;
});

/** 🪫️ Whether a rig changes anything drawn; a static scene needs no stage and no work per draw. */
export function rigNeedsStage(lane: RigLane): boolean {
  return lane.clips.length + lane.cameras.length + lane.lights.length + lane.bindings.length > 0 || lane.nodes.some((node) => node.weights.some((weight) => weight !== 0));
}

/** ⏳️ Whether to wait for a drawn scene: only where the page can draw and the rig changes what it draws. */
export function rigAwaitsStage(lane: RigLane | null, drawable: boolean): lane is RigLane {
  return drawable && lane !== null && rigNeedsStage(lane);
}

export function createRigStage(kit: RigKit, lane: RigLane, transport: () => RigTransport, view: () => RigView, group: Group) {
  const pose = createRigPose(lane);
  const nodeByName = new Map(lane.nodes.map((node, at) => [node.id, at]));
  const bindings = new Map(lane.bindings.map((binding) => [binding.instance, binding]));
  const deforms = lane.bindings.length > 0 || lane.nodes.some((node) => node.weights.some((weight) => weight !== 0));
  const moved = new Set<Object3D>();
  const deformed = new Map<Skinnable, Deformed>();
  const hidden = new Set<Object3D>();
  const silenced = new Map<Mesh, Mesh["raycast"]>();
  const scratch = new Float64Array(16);
  const matrix = new kit.Matrix4();
  let held: { camera: Camera; controls: Controls | null; enabled: boolean; position: number[]; quaternion: number[]; scale: number[]; near: number; far: number; perspective: boolean; orthographic: boolean } | null = null;
  let movingClip: string | null = null;
  let movingNodes: ReadonlySet<number> = new Set();
  let posedKey: string | null = null;
  let holding: string | null = "";

  const lights = lane.lights.map((source: RigLight) => {
    const [r, g, b] = source.color as [number, number, number];
    const light = source.type === "directional" ? new kit.DirectionalLight() : source.type === "point" ? new kit.PointLight(0xffffff, 1, source.range ?? 0, 2) : new kit.SpotLight(0xffffff, 1, source.range ?? 0, Math.min(source.outerConeAngle, Math.PI / 2), 1 - Math.min(Math.max(source.innerConeAngle / (source.outerConeAngle || 1), 0), 1), 2);
    light.color.setRGB(r, g, b);
    light.intensity = source.intensity;
    return { source, light };
  });
  const root = view().scene;
  for (const { light } of lights) {
    root.add(light);
    if ("target" in light) root.add(light.target);
  }

  const sceneMatrix = (node: number): Float64Array => {
    rigMultiply(scratch, 0, lane.frame, 0, pose.world, node * 16);
    return scratch;
  };

  const moving = (clip: RigLane["clips"][number] | null): ReadonlySet<number> => {
    if ((clip?.id ?? null) === movingClip) return movingNodes;
    movingClip = clip?.id ?? null;
    const targets = new Set((clip?.channels ?? []).filter((channel) => channel.path !== "weights").map((channel) => channel.node));
    for (const at of lane.order) if (targets.has(lane.nodes[at]!.parent)) targets.add(at);
    return (movingNodes = targets);
  };

  const place = (object: Object3D, elements: ArrayLike<number>) => {
    object.matrix.fromArray(elements as number[]);
    object.matrix.decompose(object.position, object.quaternion, object.scale);
    object.matrixWorldNeedsUpdate = true;
    object.updateMatrixWorld(true);
  };

  const release = (mesh: Skinnable) => {
    const record = deformed.get(mesh);
    if (!record) return;
    deformed.delete(mesh);
    if (mesh.geometry === record.posed) mesh.geometry = record.source;
    record.posed.dispose();
    record.skeleton?.dispose();
    if (record.skeleton) {
      delete mesh.isSkinnedMesh;
      delete mesh.skeleton;
      delete mesh.bindMatrix;
      delete mesh.bindMatrixInverse;
      delete mesh.applyBoneTransform;
      delete (mesh as { getVertexPosition?: unknown }).getVertexPosition;
    }
    mesh.morphTargetInfluences?.fill(0);
  };

  const prepare = (mesh: Skinnable, skin: number | null): Deformed | null => {
    const known = deformed.get(mesh);
    if (known && mesh.geometry === known.posed && known.skin === skin) return known;
    if (known) release(mesh);
    const source = mesh.geometry;
    const skinned = skin !== null && source.getAttribute("skinIndex") !== undefined;
    if (!skinned && !source.morphAttributes.position) return null;
    const posed = new kit.BufferGeometry();
    for (const [name, attribute] of Object.entries(source.attributes)) posed.setAttribute(name, attribute);
    posed.setIndex(source.index);
    posed.morphAttributes = source.morphAttributes;
    posed.morphTargetsRelative = source.morphTargetsRelative;
    posed.groups = source.groups;
    posed.userData = source.userData;
    if (!source.boundingBox) source.computeBoundingBox();
    if (!source.boundingSphere) source.computeBoundingSphere();
    posed.boundingBox = source.boundingBox!.clone();
    posed.boundingSphere = source.boundingSphere!.clone();
    const joints = skinned ? lane.skins[skin]!.joints : [];
    const measured = measure(source);
    if (skinned && !measured.joints.has(joints.length)) measured.joints.set(joints.length, rigJointBoxes(source.getAttribute("position").array, source.getAttribute("skinIndex").array, source.getAttribute("skinWeight").array, joints.length));
    const record: Deformed = {
      source,
      posed,
      boxes: skinned ? measured.joints.get(joints.length)! : null,
      rest: measured.rest,
      reach: measured.reach,
      skin,
      skeleton: skinned ? new kit.Skeleton(joints.map(() => new kit.Bone()), joints.map((_joint, slot) => new kit.Matrix4().fromArray([...lane.skins[skin]!.inverseBind.subarray(slot * 16, slot * 16 + 16)]))) : null,
    };
    mesh.geometry = posed;
    if (record.skeleton) {
      mesh.isSkinnedMesh = true;
      mesh.skeleton = record.skeleton;
      mesh.bindMatrix = new kit.Matrix4();
      mesh.bindMatrixInverse = new kit.Matrix4();
      mesh.getVertexPosition = kit.SkinnedMesh.prototype.getVertexPosition;
      mesh.applyBoneTransform = kit.SkinnedMesh.prototype.applyBoneTransform;
    }
    deformed.set(mesh, record);
    return record;
  };

  const deform = (mesh: Skinnable, node: number, skin: number | null) => {
    const record = prepare(mesh, skin);
    if (!record) return;
    markWorldDeformed(record.posed, holding);
    const weights = pose.weights[node]!;
    const targets = record.source.morphAttributes.position?.length ?? 0;
    let pad = 0;
    if (targets) {
      if (mesh.morphTargetInfluences?.length !== targets) mesh.morphTargetInfluences = Array.from({ length: targets }, () => 0);
      for (let target = 0; target < targets; target += 1) {
        const weight = weights[target] ?? 0;
        mesh.morphTargetInfluences![target] = weight;
        pad += Math.abs(weight) * record.reach[target]!;
      }
    }
    const bounds = rigEmptyBox();
    const grown = (source: RigBox): RigBox => source.map((value, at) => value + (at < 3 ? -pad : pad));
    if (record.skeleton) {
      const joints = lane.skins[record.skin!]!.joints;
      joints.forEach((joint, slot) => {
        record.skeleton!.bones[slot]!.matrixWorld.fromArray(pose.world as unknown as number[], joint * 16);
        const vertices = record.boxes![slot]!;
        if (vertices[0]! <= vertices[3]!) rigGrowBox(bounds, grown(vertices), pose.joints[record.skin!]!, slot * 16);
      });
      mesh.bindMatrixInverse!.copy(mesh.matrixWorld).invert().multiply(matrix.fromArray(lane.frame as number[]));
      const local = rigEmptyBox();
      rigGrowBox(local, bounds, mesh.bindMatrixInverse!.elements, 0);
      bounds.set(local);
    } else bounds.set(grown(record.rest));
    if (bounds[0]! > bounds[3]!) return;
    const posed = record.posed;
    posed.boundingBox!.min.set(bounds[0]!, bounds[1]!, bounds[2]!);
    posed.boundingBox!.max.set(bounds[3]!, bounds[4]!, bounds[5]!);
    posed.boundingBox!.getBoundingSphere(posed.boundingSphere!);
  };

  const hide = (object: Object3D) => {
    if (!object.visible && !hidden.has(object)) return;
    object.visible = false;
    hidden.add(object);
  };
  const show = (keep: ReadonlySet<Object3D>) => {
    for (const object of hidden) {
      if (keep.has(object)) continue;
      object.visible = true;
      hidden.delete(object);
    }
  };

  const index = instanceIndex(group);
  const everMoving = new Set(lane.clips.flatMap((clip) => clip.channels.map((channel) => channel.node)));
  for (const at of lane.order) if (everMoving.has(lane.nodes[at]!.parent)) everMoving.add(at);
  const posedRoots = new Set<Object3D>();
  group.userData.world3dPosedRoots = posedRoots;
  let targets: (readonly [Object3D, string, number])[] = [];
  let indexed: readonly unknown[] | null = null;

  const relevant = () => {
    const roots = index.current;
    if (roots === indexed) return targets;
    indexed = roots;
    targets = roots.flatMap(([instance, id]) => {
      const node = bindings.get(id)?.node ?? nodeByName.get(id.slice(0, id.lastIndexOf("-")));
      return node !== undefined && (bindings.has(id) || everMoving.has(node) || lane.nodes[node]!.weights.length > 0) ? [[instance, id, node] as const] : [];
    });
    return targets;
  };

  const instances = (posing: boolean, nodes: ReadonlySet<number>, stale: Set<Object3D>) => {
    for (const [instance, id, node] of relevant()) {
      const binding = bindings.get(id);
      const rest = instance.userData.world3dMatrix as readonly number[] | undefined;
      if (rest && nodes.has(node)) {
        place(instance, sceneMatrix(node));
        moved.add(instance);
      } else if (rest && moved.delete(instance)) place(instance, rest);
      if (moved.has(instance)) instance.userData.world3dPosed = "moved";
      else delete instance.userData.world3dPosed;
      if (moved.has(instance)) posedRoots.add(instance);
      else posedRoots.delete(instance);
      if (!binding && lane.nodes[node]!.weights.length === 0) continue;
      instance.traverse((object) => {
        const mesh = object as Skinnable & { isMesh?: boolean; isLine?: boolean };
        if (mesh.isMesh) {
          deform(mesh, node, binding?.skin ?? null);
          if (deformed.has(mesh)) {
            instance.userData.world3dPosed = "deformed";
            posedRoots.add(instance);
          }
        }
        else if (mesh.isLine && (binding || posing)) {
          stale.add(mesh);
          hide(mesh);
        }
      });
    }
  };

  const furniture = (): Object3D[] => {
    const own = new Set<Object3D>();
    for (let at: Object3D | null = group; at; at = at.parent) own.add(at);
    return view().scene.children.filter((child) => !own.has(child) && holdsHandle(child, 3));
  };

  const placeLights = () => {
    for (const { source, light } of lights) {
      const world = sceneMatrix(source.node);
      light.position.set(world[12]!, world[13]!, world[14]!);
      light.updateMatrixWorld();
      if (!("target" in light)) continue;
      const length = Math.hypot(world[8]!, world[9]!, world[10]!) || 1;
      light.target.position.set(world[12]! - world[8]! / length, world[13]! - world[9]! / length, world[14]! - world[10]! / length);
      light.target.updateMatrixWorld();
    }
  };

  const gumball = (handles: readonly Object3D[], playing: boolean) => {
    if (!playing) {
      for (const [mesh, raycast] of silenced) mesh.raycast = raycast;
      silenced.clear();
      return;
    }
    for (const child of handles) {
      hide(child);
      child.traverse((object) => {
        const mesh = object as Mesh & { isMesh?: boolean };
        if (!mesh.isMesh || mesh.raycast === noRaycast) return;
        silenced.set(mesh, mesh.raycast);
        mesh.raycast = noRaycast;
      });
    }
  };

  const free = () => {
    if (!held) return;
    const { camera, controls } = held;
    camera.position.fromArray(held.position);
    camera.quaternion.fromArray(held.quaternion as [number, number, number, number]);
    camera.scale.fromArray(held.scale);
    camera.near = held.near;
    camera.far = held.far;
    camera.isPerspectiveCamera = held.perspective;
    camera.isOrthographicCamera = held.orthographic;
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    if (controls) controls.enabled = held.enabled;
    setWorldCameraOwned(camera, "file-camera", false);
    held = null;
  };

  const look = (id: string | null, drawn: number | null) => {
    const source = lane.cameras.find((camera) => camera.id === id);
    const current = view();
    const camera = current.camera as Camera;
    if (!source || (held && held.camera !== camera)) free();
    if (!source) return;
    const controls = current.controls as Controls | null;
    held ??= { camera, controls, enabled: controls?.enabled ?? true, position: camera.position.toArray(), quaternion: camera.quaternion.toArray().slice(0, 4) as number[], scale: camera.scale.toArray(), near: camera.near, far: camera.far, perspective: camera.isPerspectiveCamera === true, orthographic: camera.isOrthographicCamera === true };
    if (controls) controls.enabled = false;
    setWorldCameraOwned(camera, "file-camera", true);
    matrix.fromArray(sceneMatrix(source.node) as unknown as number[]).decompose(camera.position, camera.quaternion, camera.scale);
    camera.scale.set(1, 1, 1);
    camera.updateMatrixWorld();
    const frustum = rigFrustum(source, drawn ?? current.size.width / current.size.height);
    camera.near = frustum.near;
    camera.far = frustum.far;
    camera.isPerspectiveCamera = !frustum.orthographic;
    camera.isOrthographicCamera = frustum.orthographic;
    if (frustum.orthographic) camera.projectionMatrix.makeOrthographic(frustum.left, frustum.right, frustum.top, frustum.bottom, frustum.near, frustum.far);
    else camera.projectionMatrix.makePerspective(frustum.left, frustum.right, frustum.top, frustum.bottom, frustum.near, frustum.far);
    camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
  };

  const apply = (drawn: number | null = null) => {
    const state = transport();
    const clip = state.posed ? (lane.clips.find((item) => item.id === state.clip && !item.disabled) ?? null) : null;
    const key = clip ? `${clip.id}@${state.time}` : "";
    if (key !== posedKey) poseRig(lane, pose, clip, state.time);
    posedKey = key;
    holding = state.playing ? null : key;
    const stale = new Set<Object3D>();
    if (deforms || clip || moved.size > 0 || deformed.size > 0) instances(clip !== null, moving(clip), stale);
    for (const mesh of deformed.keys()) if (!mesh.parent) release(mesh);
    const handles = state.playing ? furniture() : [];
    for (const child of handles) stale.add(child);
    show(stale);
    gumball(handles, state.playing);
    placeLights();
    look(state.camera, drawn);
  };

  const scene = view().scene as Object3D & { onBeforeRender: (...args: unknown[]) => void };
  const before = scene.onBeforeRender;
  const hook = (...args: unknown[]) => {
    before.apply(scene, args);
    const canvas = (args[0] as { readonly domElement?: { readonly width: number; readonly height: number } } | undefined)?.domElement;
    apply(canvas && canvas.height > 0 ? canvas.width / canvas.height : null);
  };
  scene.onBeforeRender = hook;
  view().invalidate();

  return {
    group,
    apply,
    release: () => {
      if (scene.onBeforeRender === hook) scene.onBeforeRender = before;
      free();
      gumball([], false);
      show(new Set());
      for (const mesh of [...deformed.keys()]) release(mesh);
      for (const [instance] of index.current) delete instance.userData.world3dPosed;
      index.release();
      delete group.userData.world3dPosedRoots;
      for (const instance of moved) if (instance.userData.world3dMatrix) place(instance, instance.userData.world3dMatrix as number[]);
      moved.clear();
      for (const { light } of lights) {
        light.removeFromParent();
        if ("target" in light) light.target.removeFromParent();
        light.dispose();
      }
      view().invalidate();
    },
  };
}

export type RigStage = ReturnType<typeof createRigStage>;
