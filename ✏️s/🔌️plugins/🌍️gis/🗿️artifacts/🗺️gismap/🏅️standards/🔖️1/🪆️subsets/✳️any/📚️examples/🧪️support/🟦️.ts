import { geoArea, geoContains } from "d3-geo";

/** 🧾️ The three feature collections of a `.gismap` map document. */
export const collections = ["positions", "routes", "regions"] as const;
/** 📍️ One feature of the neutral document fixture. */
export type Feature = { id: string; data: { lon?: number; lat?: number; points?: number[][]; ring?: number[][]; holes?: number[][][] } & Record<string, unknown> };
/** 🗺️ The feature collections of the neutral document fixture. */
export type Features = Record<(typeof collections)[number], Feature[]>;

type Node = { kind: string; text?: string; float?: number; items: number[]; members: { name: string; value: number }[] };

/** 🔎️ Decodes the value arena of a `.gismap` DSL text into its feature collections. */
export const decodeFeatures = (dsl: string): Features => {
  const rows = dsl.split("\n");
  const row = (field: string) => rows.find((line) => line.startsWith(`${field}=`)) ?? "";
  const token = /"(?:[^"\\]|\\.)*"|[{}[\]=]|[^\s{}[\]="]+/g;
  const tokens = row("values").slice("values=".length).match(token) ?? [];
  let at = 0;
  const read = (): unknown => {
    const next = tokens[at++]!;
    if (next === "[") {
      const list: unknown[] = [];
      while (tokens[at] !== "]") list.push(read());
      at++;
      return list;
    }
    if (next === "{") {
      const record: Record<string, unknown> = {};
      while (tokens[at] !== "}") {
        const key = tokens[at]!;
        at += 2;
        record[key] = read();
      }
      at++;
      return record;
    }
    return next.startsWith('"') || /^-?\d/.test(next) ? JSON.parse(next) : next;
  };
  const arena = read() as Node[];
  const value = (index: number): unknown => {
    const node = arena[index]!;
    if (node.kind === "object") return Object.fromEntries(node.members.map((member) => [member.name, value(member.value)]));
    if (node.kind === "array") return node.items.map(value);
    return node.kind === "text" ? node.text : node.float;
  };
  return Object.fromEntries(collections.map((field) => [field, [...row(field).matchAll(/\{ id="([^"]+)" value=(\d+) \}/g)].map((match) => ({ id: match[1], data: value(Number(match[2])) }))])) as Features;
};

const wound = (ring: number[][]): number[][] => {
  const closed = [...ring, ring[0]!];
  return geoArea({ type: "Polygon", coordinates: [closed] }) > 2 * Math.PI ? closed.reverse() : closed;
};

/** 🔷️ A region as a `d3-geo` spherical polygon, its holes wound against the exterior. */
export const polygon = (region: Feature) => ({ type: "Polygon" as const, coordinates: [wound(region.data.ring!), ...(region.data.holes ?? []).map((hole) => wound(hole).reverse())] });

/** 🕳️ Whether every hole vertex lies inside its region's exterior ring. */
export const holesInside = (region: Feature): boolean => (region.data.holes ?? []).flat().every((vertex) => geoContains({ type: "Polygon", coordinates: [wound(region.data.ring!)] }, vertex as [number, number]));

/** 📌️ The ids of the positions `d3-geo` finds inside each region. */
export const containment = (features: Features): Record<string, string[]> =>
  Object.fromEntries(features.regions.map((region) => [region.id, features.positions.filter((position) => geoContains(polygon(region), [position.data.lon!, position.data.lat!])).map((position) => position.id)]));
