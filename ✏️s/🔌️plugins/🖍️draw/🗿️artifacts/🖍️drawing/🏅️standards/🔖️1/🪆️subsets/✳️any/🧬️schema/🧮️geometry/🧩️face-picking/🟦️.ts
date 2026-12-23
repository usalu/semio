/** 🧩️ The shape builder's picking: the face under a point, the faces a drag runs through and what the drag does with them; twin of the Rust module. */

export type Point = readonly [number, number];
/** 💍️ The closed contours of one face; holes follow the even-odd rule. */
export type Rings = readonly (readonly Point[])[];

const SAMPLE_CAPACITY = 4096;

export type FaceAction = "unite" | "remove";
/** 🎁️ The result of one drag: the faces, the action, the shape whose style the united face takes and the shapes that lose those faces, bottom first. */
export type Pick = { readonly faces: readonly number[]; readonly action: FaceAction; readonly owner: number; readonly touched: readonly number[] };

/** 🔺️ Whether `point` lies on the filled side of the rings. */
export function holds(rings: Rings, point: Point): boolean {
  let inside = false;
  for (const ring of rings) {
    for (let at = 0, previous = ring.length - 1; at < ring.length; previous = at++) {
      const [xi, yi] = ring[at]!, [xj, yj] = ring[previous]!;
      if (yi > point[1] !== yj > point[1] && point[0] < ((xj - xi) * (point[1] - yi)) / (yj - yi) + xi) inside = !inside;
    }
  }
  return inside;
}

/** 👆️ The first face under `point`, `null` beside every face. */
export function faceAt(faces: readonly Rings[], point: Point): number | null {
  const at = faces.findIndex((rings) => holds(rings, point));
  return at < 0 ? null : at;
}

/** 🖱️ The faces a drag runs through, each once, in the order first met; the trail is sampled every `spacing` units. */
export function facesAlong(faces: readonly Rings[], trail: readonly Point[], spacing: number): readonly number[] {
  const met: number[] = [];
  const visit = (point: Point): void => {
    const face = faceAt(faces, point);
    if (face !== null && !met.includes(face)) met.push(face);
  };
  trail.filter((point) => point.every(Number.isFinite)).forEach((from, at, finite) => {
    const to = finite[at + 1];
    if (to === undefined) return visit(from);
    const steps = spacing > 0 ? Math.min(SAMPLE_CAPACITY, Math.max(1, Math.ceil(Math.sqrt((to[0] - from[0]) * (to[0] - from[0]) + (to[1] - from[1]) * (to[1] - from[1])) / spacing))) : 1;
    for (let step = 0; step < steps; step += 1) {
      const part = step / steps;
      visit([from[0] + (to[0] - from[0]) * part, from[1] + (to[1] - from[1]) * part]);
    }
  });
  return met;
}

/** 🎁️ Resolves a drag over faces whose `members` list the covering shapes; `alternate` removes, `null` met no face. */
export function pick(faces: readonly Rings[], members: readonly (readonly number[])[], trail: readonly Point[], spacing: number, alternate: boolean): Pick | null {
  const met = facesAlong(faces, trail, spacing);
  const covering = met.length ? members[met[0]!] : undefined;
  if (!covering?.length) return null;
  const touched = [...new Set(met.flatMap((face) => members[face] ?? []))].sort((a, b) => a - b);
  return { faces: met, action: alternate ? "remove" : "unite", owner: Math.max(...covering), touched };
}
