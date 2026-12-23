/** 👁️ Moves the drawn grid mesh to the heights of the open stroke and puts it back. */
import type { BufferAttribute, BufferGeometry } from "@semio-tech/ui-react";
import { TerrainStrokePreview, type TerrainPreviewBrush } from "../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🖌️brush/👁️preview/🟦️.ts";
import type { TerrainBrushSample } from "./👆️stroke.ts";

/** ⏳️ How long a released stroke stays visible while its edited grid has not arrived, before the document's heights return. */
const HOLD_MS = 3000;

type Grid = { readonly rowsMillimetres: readonly (readonly number[])[]; readonly missingSamples?: string };

/** 🗺️ One north-first grid mesh: heights, normals and elevation ramp of single south-first samples. */
class TerrainPreviewMesh {
  private readonly original: readonly Float32Array[];
  private readonly used: ReadonlySet<number>;
  private readonly range: readonly [number, number];
  private readonly cell: readonly [number, number];
  readonly geometry: BufferGeometry;
  private readonly width: number;
  private readonly exaggeration: number;

  constructor(geometry: BufferGeometry, width: number, exaggeration: number) {
    this.geometry = geometry;
    this.width = width;
    this.exaggeration = exaggeration;
    this.used = new Set(Array.from(geometry.getIndex()!.array));
    this.original = this.attributes().map((attribute) => Float32Array.from(attribute.array));
    const position = geometry.getAttribute("position");
    this.cell = [Math.max(1e-3, Math.abs(position.getX(1) - position.getX(0))), Math.max(1e-3, Math.abs(position.getY(width) - position.getY(0)))];
    let low = Infinity;
    let high = -Infinity;
    for (const vertex of this.used) {
      low = Math.min(low, position.getZ(vertex));
      high = Math.max(high, position.getZ(vertex));
    }
    this.range = [low, high > low ? high - low : 1];
  }

  apply(heights: ArrayLike<number>, ordinals: Iterable<number>): void {
    const { width, geometry } = this;
    const rows = heights.length / width;
    const position = geometry.getAttribute("position");
    const normal = geometry.getAttribute("normal");
    const ramp = geometry.getAttribute("ramp-elevation");
    const dirty = new Set<number>();
    for (const ordinal of ordinals) {
      const column = ordinal % width;
      const row = rows - 1 - Math.floor(ordinal / width);
      const vertex = row * width + column;
      if (!this.used.has(vertex)) continue;
      const z = (heights[ordinal]! / 1000) * this.exaggeration;
      position.setZ(vertex, z);
      ramp?.setY(vertex, Math.min(1, Math.max(0, (z - this.range[0]) / this.range[1])));
      dirty.add(vertex);
      if (column > 0) dirty.add(vertex - 1);
      if (column + 1 < width) dirty.add(vertex + 1);
      if (row > 0) dirty.add(vertex - width);
      if (row + 1 < rows) dirty.add(vertex + width);
    }
    for (const vertex of dirty) {
      if (!this.used.has(vertex)) continue;
      const column = vertex % width;
      const row = Math.floor(vertex / width);
      const rise = (before: number | undefined, after: number | undefined, scale: number): number => {
        const low = before !== undefined && this.used.has(before) ? before : vertex;
        const high = after !== undefined && this.used.has(after) ? after : vertex;
        const distance = Number(low !== vertex) + Number(high !== vertex);
        return distance === 0 ? 0 : (position.getZ(high) - position.getZ(low)) / (distance * scale);
      };
      const x = rise(column > 0 ? vertex - 1 : undefined, column + 1 < width ? vertex + 1 : undefined, this.cell[0]);
      const y = rise(row + 1 < rows ? vertex + width : undefined, row > 0 ? vertex - width : undefined, this.cell[1]);
      const length = Math.hypot(x, y, 1);
      normal.setXYZ(vertex, -x / length, -y / length, 1 / length);
    }
    this.commit();
  }

  restore(): void {
    this.attributes().forEach((attribute, index) => (attribute.array as Float32Array).set(this.original[index]!));
    this.commit();
  }

  private attributes() {
    return ["position", "normal", "ramp-elevation", "ramp-hillshade"].flatMap((name) => (this.geometry.getAttribute(name) as BufferAttribute | undefined) ?? []);
  }

  private commit(): void {
    for (const attribute of this.attributes()) attribute.needsUpdate = true;
    this.geometry.computeBoundingSphere();
  }
}

type Live = { readonly grid: string; readonly preview: TerrainStrokePreview; readonly mesh: TerrainPreviewMesh; readonly base: Int32Array; readonly touched: Set<number> };

/** 🎬️ One open preview, plus the released one that is held until the edited grid replaces the mesh. */
export class TerrainStrokeView {
  private live: Live | undefined;
  private held: { readonly grid: string; readonly heights: Int32Array; readonly mesh: TerrainPreviewMesh; readonly timer: ReturnType<typeof setTimeout> } | undefined;
  private readonly redraw: () => void;

  constructor(redraw: () => void = () => {}) {
    this.redraw = redraw;
  }

  begin(grid: string, brush: TerrainPreviewBrush, exaggeration: number, geometry: BufferGeometry, first: TerrainBrushSample): void {
    this.end(false);
    const { rowsMillimetres, missingSamples } = JSON.parse(grid) as Grid;
    const width = rowsMillimetres[0]?.length ?? 0;
    const held = this.held?.grid === grid && this.held.mesh.geometry === geometry ? this.held : undefined;
    if (!held) this.reset();
    const base = held?.heights ?? Int32Array.from(rowsMillimetres.flat());
    const preview = width > 1 ? TerrainStrokePreview.create(base, width, missingSamples, brush, first) : undefined;
    if (preview) this.live = { grid, preview, base, mesh: held?.mesh ?? new TerrainPreviewMesh(geometry, width, exaggeration), touched: new Set() };
  }

  follow(samples: readonly TerrainBrushSample[]): boolean {
    const live = this.live;
    if (!live) return false;
    const changed = live.preview.follow(samples);
    if (changed.length === 0) return false;
    for (const ordinal of changed) live.touched.add(ordinal);
    live.mesh.apply(live.preview.heights, changed);
    return true;
  }

  end(committed: boolean): void {
    const live = this.live;
    if (!live) return;
    this.live = undefined;
    if (!committed) return live.mesh.apply(live.base, live.touched);
    if (this.held) clearTimeout(this.held.timer);
    const timer = setTimeout(() => this.reset(), HOLD_MS);
    this.held = { grid: live.grid, heights: live.preview.heights, mesh: live.mesh, timer };
  }

  /** ↩️ Returns every previewed mesh to the document's heights. */
  reset(): void {
    const mesh = this.live?.mesh ?? this.held?.mesh;
    if (this.held) clearTimeout(this.held.timer);
    this.live = undefined;
    this.held = undefined;
    if (!mesh) return;
    mesh.restore();
    this.redraw();
  }
}
