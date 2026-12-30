/** 🌨️ Open XZ ground contours in site metres after subtracting the projected soffits. Each face is one connected patch. */
import type { Vector2 } from "../../../../../🧬️schema/🟦️.ts";

type Face = { readonly points: readonly Vector2[]; readonly hole?: readonly Vector2[] };
export type OpenGround = Readonly<Record<string, readonly Face[]>>;

const rectangle = (x0: number, z0: number, x1: number, z1: number): Face => ({ points: [[x0, z0], [x0, z1], [x1, z1], [x1, z0]] });

export const openGround: Readonly<Record<string, OpenGround>> = {
  "corner-football-house": {
    "terrain-terrace": [{
      points: [[5, -7.6], [0, -7.6], [0, 13.6], [16.3272, 13.6], [16.3272, 7.6], [5, 7.6], [5, 7.51], [0.09, 7.51], [0.09, -7.51], [5, -7.51]],
      hole: [[8.6, 9.9], [13, 9.9], [13, 12.7], [8.6, 12.7]],
    }],
    "terrain-forecourt": [{ points: [[32.1815, 0.1], [34.2447, -7.6], [20.4, -7.6], [20.3759, -7.51], [28.2827, -7.51], [26.2436, 0.1]] }],
  },
  "courtyard-pool-house": {
    "terrain-courtyard": [{
      points: [[16.5, 11.75], [21, 11.75], [21, -7.75], [16.5, -7.75], [16.5, -5.75], [16.41, -5.75], [16.41, -3.84], [9.41, -3.84], [9.41, 3.84], [16.41, 3.84], [16.41, 5.75], [16.5, 5.75], [16.5, 6.15], [16.9, 6.15], [16.9, 1.7], [11.6, 1.7], [11.6, -1.7], [20.2, -1.7], [20.2, 6.05], [20.44, 6.05], [20.44, 10.95], [17.35, 10.95], [17.35, 10.85], [16.5, 10.85]],
    }],
  },
  "hillside-badminton-house": {
    "terrain-front-lawn-west": [{ points: [[-11, -14.5], [-11, -8.5], [-4.5, -8.5], [-4.5, -11.5], [-3.95, -11.5], [-3.95, -14.5]] }],
    "terrain-front-lawn-middle": [rectangle(-0.15, -14.5, 1.8, -11.5)],
    "terrain-front-lawn-east": [{ points: [[4.1, -14.5], [4.1, -11.5], [4.5, -11.5], [4.5, -9.8], [8.2, -9.8], [8.2, -8.5], [11, -8.5], [11, -14.5]] }],
    "terrain-paving": [rectangle(-3.95, -14.5, -0.15, -11.5), rectangle(1.8, -14.5, 4.1, -11.5), rectangle(4.5, -9.8, 8.2, -8.5)],
    "entrance-step": [],
    "garage-ramp": [],
  },
  "slope-cantilever-house": {
    paving: [
      { points: [[2.4, -3], [3.6, -3], [3.6, -3.8], [5.75, -3.8], [5.75, -5], [3.6, -5], [3.6, -7], [2.4, -7]] },
      { points: [[0, 12], [0.25, 12], [0.25, 13.75], [5.75, 13.75], [5.75, 11.25], [2.5, 11.25], [2.5, 3.75], [5.75, 3.75], [5.75, 3], [0, 3]] },
    ],
    "lower-paving": [{ points: [[9.52, -3], [10, -3], [10, 3], [9.52, 3], [9.52, 4], [9.02, 4], [9.02, 7], [11.02, 7], [11.02, 4], [10.52, 4], [10.52, -3.8], [9.52, -3.8]] }],
  },
  "stacked-box-house": {
    "terrace-paving": [{
      points: [[10.15, -2], [10.15, -4.4], [7.6, -4.4], [7.6, -13.7], [-7.6, -13.7], [-7.6, -2.0703], [-7, -3.1096], [-7, -5], [-5.9086, -5], [-5.754, -5.2677], [-5.2903, -5], [7, -5], [7, -2]],
      hole: [[-6.75, -12.75], [3.75, -12.75], [3.75, -8.25], [-6.75, -8.25]],
    }],
    "forecourt-paving": [
      { points: [[-10, -1.8], [-10, 4], [-15, 4], [-15, 6.5], [2.6082, 6.5], [-1.4341, 4.1662], [-2.0544, 4], [-7, 4], [-7, 0.9527], [-8.759, -0.0629], [-7.7561, -1.8]] },
      { points: [[17, 6.5], [17, 4], [11.7967, 4], [11.1269, 6.5]] },
      { points: [[7.2757, 6.5], [6.7078, 6.3478], [6.6199, 6.5]] },
    ],
  },
  "street-court-house": {
    "terrain-forecourt": [{ points: [[9.97, 4.9], [14, 4.9], [14, -4.47], [13.97, -4.47], [13.97, 4.47], [9.97, 4.47]] }],
  },
  "twin-cantilever-house": {
    "terrain-paving": [rectangle(1.2, -10.1, 4, -5.5), rectangle(11, -15, 14, -8.9), rectangle(6.65, -15, 8.35, -12.5)],
    "terrain-entrance-step": [],
    "terrain-entrance-podium": [],
  },
};

/** 🏡 The Lavaux west lawn path also contains the centre strip and rear garden. Subtract the source rectangles under even-odd fill before adding the open patches. */
export const groupedGround: Readonly<Record<string, Readonly<Record<string, Face>>>> = {
  "terrain-front-lawn-west": {
    "terrain-front-lawn-west": rectangle(-11, -14.5, -3.95, -8.5),
    "terrain-front-lawn-middle": rectangle(-0.15, -14.5, 1.8, -8.5),
  },
};
