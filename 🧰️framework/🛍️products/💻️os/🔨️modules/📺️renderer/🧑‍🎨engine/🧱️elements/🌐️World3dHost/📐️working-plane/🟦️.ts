/** 📐️ The working plane of an armed tool: the guest states it in the scene's selection lane, the host intersects the pointer ray with it.
 * @see ../🧬️schema/🧭️engagement/🔣️.json */
import { Vector3, type Camera as ThreeCamera } from "three";
import { contextPickV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { world3dInstanceInteractionTarget } from "../🔗️instance-selection/🟦️.ts";
import type { World3dSection } from "@semio-tech/framework";
import { resolveClickInstanceId, worldRayFromNdc } from "../🎯️marquee-and-bridges/🟦️.tsx";

export type World3dVector = readonly [number, number, number];
export type World3dWorkingPlane = { readonly origin: World3dVector; readonly xAxis: World3dVector; readonly yAxis: World3dVector };
export type World3dPlanePick = { readonly position: [number, number, number]; readonly unitsPerPixel: number };

/** 🌍️ The plane of a scene that states none: the world ground z=0. */
export const WORLD3D_GROUND_PLANE: World3dWorkingPlane = { origin: [0, 0, 0], xAxis: [1, 0, 0], yAxis: [0, 1, 0] };

/** 🚫️ The smallest |cosine| between pointer ray and plane normal that still yields a point; a flatter ray would land far away. */
export const WORLD3D_PLANE_MIN_INCIDENCE = 0.02;

type Ray = { origin: Vector3; direction: Vector3 };

function rayAt(x: number, y: number, rect: DOMRect, camera: ThreeCamera): Ray | null {
  return worldRayFromNdc(((x - rect.left) / rect.width) * 2 - 1, 1 - ((y - rect.top) / rect.height) * 2, camera);
}

/** 🔦️ The pointer ray as plain triples for an engagement message; nothing when the camera yields none. */
export function world3dPointerRay(clientX: number, clientY: number, rect: DOMRect, camera: ThreeCamera): { readonly rayOrigin: [number, number, number]; readonly rayDirection: [number, number, number] } | null {
  const ray = rect.width > 0 && rect.height > 0 ? rayAt(clientX, clientY, rect, camera) : null;
  return ray ? { rayOrigin: [ray.origin.x, ray.origin.y, ray.origin.z], rayDirection: [ray.direction.x, ray.direction.y, ray.direction.z] } : null;
}

/** 🎯️ Where the pointer ray meets `plane`, with the world length one pixel covers there, so tolerances follow zoom. Null when the ray misses or grazes the plane. */
export function raycastWorkingPlane(clientX: number, clientY: number, rect: DOMRect, camera: ThreeCamera, plane: World3dWorkingPlane = WORLD3D_GROUND_PLANE): World3dPlanePick | null {
  if (rect.width <= 0 || rect.height <= 0) return null;
  const normal = new Vector3(...plane.xAxis).cross(new Vector3(...plane.yAxis)).normalize();
  if (normal.lengthSq() < 0.5) return null;
  const origin = new Vector3(...plane.origin);
  const meet = (x: number, y: number): Vector3 | null => {
    const ray = rayAt(x, y, rect, camera);
    if (!ray) return null;
    const incidence = ray.direction.dot(normal);
    if (Math.abs(incidence) < WORLD3D_PLANE_MIN_INCIDENCE) return null;
    const distance = origin.clone().sub(ray.origin).dot(normal) / incidence;
    return distance >= 0 ? ray.origin.addScaledVector(ray.direction, distance) : null;
  };
  const hit = meet(clientX, clientY);
  if (!hit) return null;
  const spans = [meet(clientX + 1, clientY), meet(clientX, clientY + 1)].flatMap((beside) => (beside ? [beside.distanceTo(hit)] : []));
  return spans.length ? { position: [hit.x, hit.y, hit.z], unitsPerPixel: Math.min(...spans) } : null;
}

type EngagementState = { readonly engagementSessionActive?: boolean; readonly engagementOnSelection?: boolean; readonly ids?: readonly string[] };
type Press = { readonly clientX: number; readonly clientY: number; readonly shiftKey: boolean; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly altKey: boolean };

/** ✏️ Whether the armed tool owns every left press; under the select tool it owns only presses on the selection. */
export function world3dEngagedEverywhere(selection: EngagementState): boolean {
  return selection.engagementSessionActive === true && selection.engagementOnSelection !== true;
}

/** 👆️ Whether this left press belongs to the engaged tool, decided by the host's own pick so it needs no guest round trip. A part drawn as selected counts too: a selected whole, such as a zone, is grabbed by its walls. */
export function world3dPressEngages(press: Press, selection: EngagementState, instances: Parameters<typeof resolveClickInstanceId>[0], meshes: Parameters<typeof resolveClickInstanceId>[1], rect: DOMRect, camera: ThreeCamera, section?: World3dSection): boolean {
  if (world3dEngagedEverywhere(selection)) return !press.altKey;
  if (selection.engagementSessionActive !== true || press.shiftKey || press.ctrlKey || press.metaKey || press.altKey) return false;
  const hit = resolveClickInstanceId(instances, meshes, { x: press.clientX - rect.left, y: press.clientY - rect.top }, rect, camera, section);
  return hit !== null && hit !== undefined && ((selection.ids ?? []).includes(hit) || instances.some((instance) => instance.id === hit && instance.selected === true));
}

/** 🖌️ Whether a press lands on a drawn instance, where a paint-mode drag paints instead of orbiting. */
export function world3dPressHitsModel(press: { readonly clientX: number; readonly clientY: number }, instances: Parameters<typeof resolveClickInstanceId>[0], meshes: Parameters<typeof resolveClickInstanceId>[1], rect: DOMRect, camera: ThreeCamera, section?: World3dSection): boolean {
  return (resolveClickInstanceId(instances, meshes, { x: press.clientX - rect.left, y: press.clientY - rect.top }, rect, camera, section) ?? null) !== null;
}

const NAVIGATION_HINTS = {
  en: "Orbit: middle drag or Alt+drag. Pan: right drag or Shift+middle drag.",
  de: "Drehen: mittlere Maustaste oder Alt+Ziehen. Verschieben: rechte Maustaste oder Umschalt+mittlere Maustaste.",
} as const;

/** 🧭️ How to move the camera while a tool holds the left button. */
export function world3dArmedNavigationHint(locale: string | undefined): string {
  return NAVIGATION_HINTS[(locale ?? "en").toLowerCase().split(/[-_]/)[0] === "de" ? "de" : "en"];
}

/** 🖱️ What a context menu opened by pointer (secondary button, long press, ctrl click) is about: the instance drawn there (`id`) and the `interactionSelect` that selects it first when it is not selected yet. A menu from the keyboard, empty space, a running gesture or a component selection picks nothing. */
export function world3dContextPickV1(
  press: { readonly button: number; readonly ctrlKey: boolean; readonly clientX: number; readonly clientY: number },
  state: { readonly domainId: string | null | undefined; readonly granularity: string; readonly selection: { readonly ids?: readonly string[]; readonly componentIds?: readonly unknown[]; readonly engagementGesture?: boolean }; readonly instances: Parameters<typeof resolveClickInstanceId>[0]; readonly meshes: Parameters<typeof resolveClickInstanceId>[1]; readonly rect: { readonly left: number; readonly top: number }; readonly camera: Parameters<typeof resolveClickInstanceId>[4] | null; readonly section?: World3dSection },
): { readonly id: string | null; readonly pick: ReturnType<typeof contextPickV1> } {
  const none = { id: null, pick: null };
  if ((press.button !== 2 && !press.ctrlKey) || !state.camera) return none;
  const id = resolveClickInstanceId(state.instances, state.meshes, { x: press.clientX - state.rect.left, y: press.clientY - state.rect.top }, state.rect as DOMRect, state.camera, state.section) ?? null;
  if (id === null) return none;
  const selected = state.selection.ids ?? [];
  if (!state.domainId || state.selection.engagementGesture === true || (state.selection.componentIds?.length ?? 0) > 0 || selected.includes(id)) return { id, pick: null };
  const target = world3dInstanceInteractionTarget(state.instances, id, state.granularity);
  return { id, pick: contextPickV1({ domainId: state.domainId, granularity: target.granularity }, target.id, selected) };
}

/** 🧹️ Whether the select tool shows a selection a touch user can clear. */
export function world3dTouchClearableV1(activeUtility: string | null | undefined, selection: { readonly ids?: readonly unknown[]; readonly componentIds?: readonly unknown[] }): boolean {
  return (!activeUtility || activeUtility.startsWith("select")) && ((selection.ids?.length ?? 0) > 0 || (selection.componentIds?.length ?? 0) > 0);
}
