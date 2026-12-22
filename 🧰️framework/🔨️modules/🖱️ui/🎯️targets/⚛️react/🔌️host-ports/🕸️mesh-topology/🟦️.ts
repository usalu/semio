/** 🕸️ View-independent edge adjacency of one mesh for creases, boundaries and silhouettes. */

export type MeshPoint = readonly [number, number, number];
export type MeshTriangle = readonly [MeshPoint, MeshPoint, MeshPoint];
export type MeshSegment = readonly [MeshPoint, MeshPoint];

/** 👁️ Where a contour is seen from: the vector towards the viewer of a parallel projection, or the eye of a perspective one. */
export type MeshView = { readonly direction: MeshPoint } | { readonly eye: MeshPoint };

/** 🪶️ Which lines answer a silhouette query: mesh edges, or zero crossings of the interpolated vertex normals where a view is given. */
export interface SilhouetteQuery {
  readonly facing: ArrayLike<number>;
  readonly view?: MeshView;
}

const ANGLE_ROUNDING = 1e-12;

interface Face {
  readonly corners: readonly [number, number, number];
  readonly normal: MeshPoint;
  readonly normals: MeshTriangle | undefined;
}

interface Tables {
  readonly positions: MeshPoint[];
  readonly faces: Face[];
  readonly edges: number[];
  readonly start: Int32Array;
  readonly incident: Int32Array;
}

const dot = (a: MeshPoint, b: MeshPoint) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

const precedes = (a: MeshPoint, b: MeshPoint) => (a[0] !== b[0] ? a[0] < b[0] : a[1] !== b[1] ? a[1] < b[1] : a[2] < b[2]);

/** 🧱️ Collects triangles; every call does a constant amount of work apart from table growth. */
export class MeshTopologyBuilder {
  private readonly welded = new Map<string, number>();
  private readonly lookup = new Map<string, number>();
  private readonly positions: MeshPoint[] = [];
  private readonly faces: Face[] = [];
  private readonly edges: number[] = [];
  private readonly incidences: number[] = [];
  private start: Int32Array | undefined;
  private cursor: Int32Array | undefined;
  private incident: Int32Array | undefined;
  private counted = 0;
  private summed = 0;
  private filled = 0;

  /** 🔺️ Adds one triangle with optional vertex normals and returns its face index; a degenerate triangle keeps its index and joins no edge. */
  add(points: MeshTriangle, normals?: MeshTriangle): number {
    const face = this.faces.length;
    const corners = points.map((point) => {
      const key = `${point[0]},${point[1]},${point[2]}`;
      let index = this.welded.get(key);
      if (index === undefined) {
        index = this.positions.push([point[0] || 0, point[1] || 0, point[2] || 0]) - 1;
        this.welded.set(key, index);
      }
      return index;
    }) as [number, number, number];
    const [a, b, c] = corners.map((corner) => this.positions[corner]!) as [MeshPoint, MeshPoint, MeshPoint];
    const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
    const cross: MeshPoint = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    const length = Math.sqrt(dot(cross, cross));
    const solid = Number.isFinite(length) && length > 0;
    this.faces.push({ corners, normal: solid ? [cross[0] / length, cross[1] / length, cross[2] / length] : [0, 0, 0], normals });
    if (!solid) return face;
    for (let side = 0; side < 3; side++) {
      const from = corners[side]!, to = corners[(side + 1) % 3]!;
      const forward = precedes(this.positions[from]!, this.positions[to]!);
      const first = forward ? from : to, second = forward ? to : from;
      const key = `${first},${second}`;
      let edge = this.lookup.get(key);
      if (edge === undefined) {
        edge = this.edges.push(first, second) / 2 - 1;
        this.lookup.set(key, edge);
      }
      this.incidences.push(edge, face * 2 + Number(forward));
    }
    return face;
  }

  /** ⏳️ Builds the flat adjacency in at most `budget` units and hands out the topology once complete. */
  step(budget: number): MeshTopology | undefined {
    let left = Math.max(1, budget);
    const edges = this.edges.length / 2, total = this.incidences.length / 2;
    this.start ??= new Int32Array(edges + 1);
    this.cursor ??= new Int32Array(edges);
    this.incident ??= new Int32Array(total);
    for (; left > 0 && this.counted < total; this.counted++, left--) this.start[this.incidences[this.counted * 2]! + 1]!++;
    for (; left > 0 && this.summed < edges; this.summed++, left--) {
      this.cursor[this.summed] = this.start[this.summed]!;
      this.start[this.summed + 1]! += this.start[this.summed]!;
    }
    for (; left > 0 && this.filled < total; this.filled++, left--) {
      const edge = this.incidences[this.filled * 2]!;
      this.incident[this.cursor[edge]!++] = this.incidences[this.filled * 2 + 1]!;
    }
    if (left === 0) return undefined;
    return new MeshTopology({ positions: this.positions, faces: this.faces, edges: this.edges, start: this.start, incident: this.incident });
  }
}

/** 🕸️ Unique edges of a mesh welded by exact position, each with its faces in flat arrays. */
export class MeshTopology {
  constructor(private readonly tables: Tables) {}

  get faces(): number {
    return this.tables.faces.length;
  }

  get edges(): number {
    return this.tables.edges.length / 2;
  }

  /** 📍️ The welded end points of an edge, the lexicographically smaller one first. */
  points(edge: number): MeshSegment {
    return [this.tables.positions[this.tables.edges[edge * 2]!]!, this.tables.positions[this.tables.edges[edge * 2 + 1]!]!];
  }

  /** 👥️ The faces that share an edge. */
  edgeFaces(edge: number): number[] {
    return Array.from(this.entries(edge), (entry) => entry >> 1);
  }

  /** 🧭️ The unit normal of a face by winding, zero for a degenerate one. */
  normal(face: number): MeshPoint {
    return this.tables.faces[face]!.normal;
  }

  private entries(edge: number): Int32Array {
    return this.tables.incident.subarray(this.tables.start[edge]!, this.tables.start[edge + 1]!);
  }

  isBoundary(edge: number): boolean {
    return this.tables.start[edge + 1]! - this.tables.start[edge]! === 1;
  }

  /** ⛰️ Whether two faces of an edge meet at more than `angle` degrees, independent of their winding. */
  isCrease(edge: number, angle: number): boolean {
    const entries = this.entries(edge);
    if (entries.length < 2 || angle >= 180) return false;
    if (entries.length * (180 - angle) > 360) return true;
    const limit = Math.cos((Math.max(angle, 0) * Math.PI) / 180) - ANGLE_ROUNDING;
    for (let i = 0; i < entries.length; i++) {
      for (let j = i + 1; j < entries.length; j++) {
        const a = entries[i]!, b = entries[j]!;
        const orientation = (a & 1) === (b & 1) ? -1 : 1;
        if (orientation * dot(this.normal(a >> 1), this.normal(b >> 1)) < limit) return true;
      }
    }
    return false;
  }

  /** 🪶️ Whether two faces of an edge project onto the same side of it; `facing` holds one signed screen area or view dot product per face, not finite for a face that is not seen at all. */
  isSilhouette(edge: number, facing: ArrayLike<number>): boolean {
    const seen = [false, false];
    for (const entry of this.entries(edge)) {
      const value = facing[entry >> 1];
      if (value === undefined || !Number.isFinite(value)) continue;
      const side = Number((value > 0) !== ((entry & 1) === 1));
      if (seen[side]) return true;
      seen[side] = true;
    }
    return false;
  }

  /** 🔪️ Whether the faces of an edge disagree about a vertex normal or lack one. */
  isHard(edge: number): boolean {
    const ends = [this.tables.edges[edge * 2]!, this.tables.edges[edge * 2 + 1]!];
    let first: MeshPoint[] | undefined;
    for (const entry of this.entries(edge)) {
      const face = this.tables.faces[entry >> 1]!;
      if (!face.normals) return true;
      const normals = ends.map((end) => face.normals![face.corners.indexOf(end)]!);
      if (first && normals.some((normal, end) => normal.some((value, axis) => value !== first![end]![axis]))) return true;
      first ??= normals;
    }
    return first === undefined;
  }

  /** 🌊️ The segment of a face on which the interpolated vertex normal is perpendicular to the view; faces that share both normals of an edge share the crossing bit for bit. */
  contour(face: number, view: MeshView): MeshSegment | undefined {
    const { corners, normal, normals } = this.tables.faces[face]!;
    if (!normals || (normal[0] === 0 && normal[1] === 0 && normal[2] === 0)) return undefined;
    const points = corners.map((corner) => this.tables.positions[corner]!);
    const values = points.map((point, corner) => dot(normals[corner]!, "direction" in view ? view.direction : [view.eye[0] - point[0], view.eye[1] - point[1], view.eye[2] - point[2]]));
    const crossings: MeshPoint[] = [];
    for (let side = 0; side < 3; side++) {
      const next = (side + 1) % 3;
      if (values[side]! > 0 === values[next]! > 0) continue;
      const [from, to] = precedes(points[side]!, points[next]!) ? [side, next] : [next, side];
      const at = values[from]! / (values[from]! - values[to]!);
      const a = points[from]!, b = points[to]!;
      crossings.push([Math.fround(a[0] + at * (b[0] - a[0])), Math.fround(a[1] + at * (b[1] - a[1])), Math.fround(a[2] + at * (b[2] - a[2]))]);
    }
    const [a, b] = crossings;
    return a && b && a.some((value, axis) => value !== b[axis]) ? [a, b] : undefined;
  }

  *boundaries(): Generator<number> {
    for (let edge = 0; edge < this.edges; edge++) if (this.isBoundary(edge)) yield edge;
  }

  *creases(angle: number): Generator<number> {
    for (let edge = 0; edge < this.edges; edge++) if (this.isCrease(edge, angle)) yield edge;
  }

  /** 🪶️ Silhouette segments, linear in faces and edges. */
  *silhouettes({ facing, view }: SilhouetteQuery): Generator<MeshSegment> {
    if (view) {
      for (let face = 0; face < this.faces; face++) {
        const segment = this.contour(face, view);
        if (segment) yield segment;
      }
    }
    for (let edge = 0; edge < this.edges; edge++) if ((!view || this.isHard(edge)) && this.isSilhouette(edge, facing)) yield this.points(edge);
  }
}
