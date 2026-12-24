/** 🗣️ Why picked edges cannot be blended, in every language. */
export const BLEND_REFUSALS = {
  "pick-solid-edges": { en: "pick edges of a solid, or a flat face without openings", de: "wähle Kanten eines Körpers oder eine ebene Fläche ohne Öffnungen" },
  "edges-one-solid": { en: "all edges must belong to one solid", de: "alle Kanten müssen zum selben Körper gehören" },
  "edge-gone": { en: "a picked edge is no longer part of the solid", de: "eine gewählte Kante gehört nicht mehr zum Körper" },
  "edge-curved": { en: "only straight edges and full circles can be blended yet", de: "bisher lassen sich nur gerade Kanten und volle Kreise runden oder fasen" },
  "face-curved": { en: "only edges between flat faces, or of a cylinder standing square to one, can be blended yet", de: "bisher lassen sich nur Kanten zwischen ebenen Flächen oder an einem senkrecht stehenden Zylinder runden oder fasen" },
  "faces-flat": { en: "the two faces of this edge are level with each other", de: "die beiden Flächen dieser Kante liegen in einer Ebene" },
  "corner-mixed": { en: "a corner with inward and outward edges cannot be blended yet", de: "eine Ecke mit inneren und äußeren Kanten lässt sich noch nicht runden oder fasen" },
  "corner-unequal": { en: "these two edges meet at different angles: add the third edge or drop one", de: "diese beiden Kanten treffen unter verschiedenen Winkeln zusammen: nimm die dritte Kante dazu oder eine weg" },
  "corner-skewed": { en: "this corner is too skewed to blend all three edges", de: "diese Ecke ist zu schief, um alle drei Kanten zu runden oder zu fasen" },
  "corner-crowded": { en: "more than three edges meet at a corner", de: "in einer Ecke treffen mehr als drei Kanten zusammen" },
  "no-edges": { en: "pick at least one edge", de: "wähle mindestens eine Kante" },
  "radius-too-large": { en: "the size must be at most {subject}", de: "das Maß darf höchstens {subject} sein" },
} as const satisfies Readonly<Record<string, { readonly en: string; readonly de: string }>>;

export type BlendRefusalCode = keyof typeof BLEND_REFUSALS;
