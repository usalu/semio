/** 🌊️ How the world of an asset lands on the canvas of a 3D viewer: the staffage world point (ahead x, up y, left z) goes through the camera of the viewer to the pixels of the canvas, and the eye of the camera comes back in the same world, so the marks of the air flow behind the model are hidden. The single 3D stage and the 3D playground share it; a placement of the playground adds its {@link Standing}.
 *
 * @see ../🖥️stage/🟦️.ts — the 3D stage of one asset
 * @see ../../🧪️playground/🧊️model/🟦️.tsx — the 3D playground
 * @see ../../🌊️flow/🖌️overlay/🟦️.ts — the overlay that takes the projection
 */
import { CSS_PX_PER_MM } from "@teaching/staffage";
import { ModelViewer, projectionMatrix, viewMatrix } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { FlowProjection } from "../../🌊️flow/🖌️overlay/🟦️.ts";

/** 🔎️ The size of the flow marks of the 3D view relative to their paper size at print zoom. */
export const FLOW_MARK_SCALE = 1.5;

/** 📍️ Where an asset stands in a scene of several: its ground point (`xM` ahead, `zM` left, metres), its turn about the vertical (`yawDeg`, positive turns the forward direction to the left) and `rootM`, how far the rig root of the shown instant travelled ahead (a planted figure walks in place, so the scene takes it back). */
export type Standing = { readonly xM: number; readonly zM: number; readonly yawDeg: number; readonly rootM: number };

/** 🧱️ The matrices a projection reads, reused between calls. */
export type Matrices = { readonly view: Float32Array; readonly projection: Float32Array };

/** 🧱️ Fresh matrices. */
export const newMatrices = (): Matrices => ({ view: new Float32Array(16), projection: new Float32Array(16) });

/** 🧭️ A point of the asset in the scene and back: `place` turns it about its origin and carries it to its ground point, `unplaceVector` turns a direction of the scene into the asset's own frame. */
export function standingOf(standing: Standing): { readonly place: (x: number, z: number) => readonly [number, number]; readonly unplace: (x: number, z: number) => readonly [number, number] } {
  const angle = (standing.yawDeg * Math.PI) / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  return {
    place: (x, z) => [standing.xM + (x - standing.rootM) * cos - z * sin, standing.zM + (x - standing.rootM) * sin + z * cos],
    unplace: (x, z) => [x * cos + z * sin, -x * sin + z * cos],
  };
}

/** 🌊️ The projection of `viewer` onto `canvas` (`null` while the canvas has no size); `standing` places the asset in a scene of several. */
export function viewerProjection(viewer: ModelViewer, canvas: { readonly clientWidth: number; readonly clientHeight: number }, matrices: Matrices, standing?: Standing): FlowProjection | null {
  if (canvas.clientWidth === 0 || canvas.clientHeight === 0) return null;
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const camera = viewer.getCamera();
  const view = viewMatrix(camera, matrices.view) as Float32Array;
  const projection = projectionMatrix(camera, width / height, matrices.projection) as Float32Array;
  const eye = (row: 0 | 1 | 2): number => -(view[4 * row]! * view[12]! + view[4 * row + 1]! * view[13]! + view[4 * row + 2]! * view[14]!);
  const frame = standing === undefined ? null : standingOf(standing);
  const local = (x: number, y: number, z: number): { readonly x: number; readonly y: number; readonly z: number } => {
    if (frame === null || standing === undefined) return { x, y, z };
    const [lx, lz] = frame.unplace(x - standing.xM, z - standing.zM);
    return { x: lx + standing.rootM, y, z: lz };
  };
  const toward = (x: number, y: number, z: number): { readonly x: number; readonly y: number; readonly z: number } => {
    if (frame === null) return { x, y, z };
    const [lx, lz] = frame.unplace(x, z);
    return { x: lx, y, z: lz };
  };
  return {
    pxPerMm: CSS_PX_PER_MM * FLOW_MARK_SCALE,
    eye: projection[11] === 0 ? { toward: toward(view[10]!, view[6]!, view[2]!) } : { at: local(eye(2), eye(1), eye(0)) },
    project: (at, out) => {
      const [wx, wz] = frame === null ? [at.x, at.z] : frame.place(at.x, at.z);
      const x = wz, y = at.y, z = wx;
      const ex = view[0]! * x + view[4]! * y + view[8]! * z + view[12]!;
      const ey = view[1]! * x + view[5]! * y + view[9]! * z + view[13]!;
      const ez = view[2]! * x + view[6]! * y + view[10]! * z + view[14]!;
      const w = projection[11]! * ez + projection[15]!;
      if (w <= 1e-6) return false;
      out[0] = ((projection[0]! * ex) / w / 2 + 0.5) * width;
      out[1] = (0.5 - (projection[5]! * ey) / w / 2) * height;
      return true;
    },
  };
}
