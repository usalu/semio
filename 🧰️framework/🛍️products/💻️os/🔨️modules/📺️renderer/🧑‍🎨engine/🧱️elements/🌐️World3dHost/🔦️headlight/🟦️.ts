/** 🔦️ Where the light that follows the camera stands: a directional light aimed at the origin, placed against the view
 * direction and lifted towards the screen's upper left, so the side the person looks at is lit from every angle. */
export type World3dVector = readonly [number, number, number];

/** 🔦️ How far the light leans towards screen-left and screen-up per unit of looking back at the scene. */
export const WORLD3D_HEADLIGHT_LEAN = { left: 0.35, up: 0.55 } as const;

/** 🔦️ The unit position of the headlight of a camera looking along `forward` with `up` up; both unit and orthogonal. */
export function world3dHeadlightPosition(forward: World3dVector, up: World3dVector): [number, number, number] {
  const right: World3dVector = [forward[1] * up[2] - forward[2] * up[1], forward[2] * up[0] - forward[0] * up[2], forward[0] * up[1] - forward[1] * up[0]];
  const leaning = [0, 1, 2].map((axis) => -forward[axis]! - WORLD3D_HEADLIGHT_LEAN.left * right[axis]! + WORLD3D_HEADLIGHT_LEAN.up * up[axis]!) as [number, number, number];
  const length = Math.hypot(...leaning) || 1;
  return leaning.map((value) => value / length) as [number, number, number];
}
