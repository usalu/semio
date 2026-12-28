/** 🧲️ TiledMapHost snapping: the existing overlay vertex a placed or dragged vertex takes over, found in a packed R-tree over the vertices. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";
import type { MapScreenPoint, MapView } from "../🔭️map-view/🟦️.ts";

export const MAP_SNAP_RADIUS_PX = 10;
export type MapSnapCandidate = { readonly at: MapLonLat; readonly screen: MapScreenPoint };

type Entry = { readonly at: MapLonLat; readonly shape: number; readonly ring: number; readonly vertex: number; readonly order: number };
type Node = { west: number; south: number; east: number; north: number; readonly children: readonly Node[]; readonly entries: readonly Entry[] };

const NODE_CAPACITY = 16;

function bound(children: readonly Node[], entries: readonly Entry[]): Node {
  const node: Node = { west: Infinity, south: Infinity, east: -Infinity, north: -Infinity, children, entries };
  const grow = (west: number, south: number, east: number, north: number): void => {
    node.west = Math.min(node.west, west);
    node.south = Math.min(node.south, south);
    node.east = Math.max(node.east, east);
    node.north = Math.max(node.north, north);
  };
  for (const child of children) grow(child.west, child.south, child.east, child.north);
  for (const { at } of entries) grow(at[0], at[1], at[0], at[1]);
  return node;
}

const chunks = <T>(rows: readonly T[], size: number): T[][] => Array.from({ length: Math.ceil(rows.length / size) }, (_, index) => rows.slice(index * size, (index + 1) * size));

/** 🌳️ Sort-tile-recursive packing: longitude strips, each cut by latitude. */
function pack(entries: Entry[]): Node | null {
  if (entries.length === 0) return null;
  const strip = Math.ceil(Math.sqrt(entries.length / NODE_CAPACITY)) * NODE_CAPACITY;
  let level = chunks(entries.sort((a, b) => a.at[0] - b.at[0]), strip).flatMap((rows) => chunks(rows.sort((a, b) => a.at[1] - b.at[1]), NODE_CAPACITY).map((leaf) => bound([], leaf)));
  while (level.length > 1) level = chunks(level, NODE_CAPACITY).map((children) => bound(children, []));
  return level[0];
}

/** 🗂️ Indexes the shapes' vertices by place, so one index serves every camera. The query returns the vertex nearest to a screen point within the radius, the first listed of equally near ones, without those `skip` names; `project` must be monotonic in longitude and in latitude. */
export function createMapSnapIndex<S extends { readonly coordinates: readonly MapLonLat[]; readonly holes?: readonly (readonly MapLonLat[])[] }>(shapes: readonly S[]) {
  const entries: Entry[] = [];
  shapes.forEach((shape, index) => [shape.coordinates, ...(shape.holes ?? [])].forEach((vertices, ring) => vertices.forEach((at, vertex) => entries.push({ at, shape: index, ring, vertex, order: entries.length }))));
  const root = pack(entries);
  return (point: MapScreenPoint, project: MapView["project"], skip?: (shape: S, vertex: number, ring: number) => boolean, radius = MAP_SNAP_RADIUS_PX): MapSnapCandidate | null => {
    let best: MapSnapCandidate | null = null;
    let order = Infinity;
    let distance = radius;
    const visit = (node: Node): void => {
      const a = project([node.west, node.south]);
      const b = project([node.east, node.north]);
      const dx = Math.max(Math.min(a.x, b.x) - point.x, point.x - Math.max(a.x, b.x), 0);
      const dy = Math.max(Math.min(a.y, b.y) - point.y, point.y - Math.max(a.y, b.y), 0);
      if (Math.hypot(dx, dy) > distance) return;
      for (const child of node.children) visit(child);
      for (const entry of node.entries) {
        const screen = project(entry.at);
        const next = Math.hypot(screen.x - point.x, screen.y - point.y);
        if (!(next < distance || (next === distance && entry.order < order)) || skip?.(shapes[entry.shape], entry.vertex, entry.ring)) continue;
        best = { at: entry.at, screen };
        order = entry.order;
        distance = next;
      }
    };
    if (root) visit(root);
    return best;
  };
}
