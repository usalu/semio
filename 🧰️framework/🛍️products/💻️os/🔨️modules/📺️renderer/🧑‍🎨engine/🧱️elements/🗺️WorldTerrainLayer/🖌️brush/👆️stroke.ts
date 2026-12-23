/** 🖌️ One captured pointer's ordered authored-grid samples. */
export type TerrainBrushSample = readonly [column: number, row: number];

export const MAX_TERRAIN_STROKE_SAMPLES = 64;

const distance = (left: TerrainBrushSample, right: TerrainBrushSample): number =>
  Math.max(Math.abs(left[0] - right[0]), Math.abs(left[1] - right[1]));

/** 🔓️ Ends a gesture: whether it is applied, and every sample it retained. */
export type TerrainStrokeRelease = (committed: boolean, samples: readonly TerrainBrushSample[]) => void;

type ActiveStroke = {
  readonly pointer: number;
  readonly spacing: number;
  readonly samples: TerrainBrushSample[];
  readonly release: TerrainStrokeRelease;
  stamps: number;
  limited: boolean;
};

/** 🎟️ Collects one bounded gesture and exposes its samples exactly once on a valid release. */
export class TerrainBrushStroke {
  private active: ActiveStroke | undefined;
  private full = false;

  /** 🚧️ Whether the last stroke reached the sample limit and was cut there. */
  get limited(): boolean {
    return this.full;
  }

  /** 🧵️ The ordered samples retained so far by the open stroke. */
  get samples(): readonly TerrainBrushSample[] {
    return this.active?.samples ?? [];
  }

  begin(pointer: number, radius: number, sample: TerrainBrushSample, release: TerrainStrokeRelease): boolean {
    if (this.active) return false;
    this.full = false;
    this.active = { pointer, spacing: Math.max(1, Math.floor((radius + 1) / 2)), samples: [sample], stamps: 1, limited: false, release };
    return true;
  }

  owns(pointer: number): boolean {
    return this.active?.pointer === pointer;
  }

  move(pointer: number, sample: TerrainBrushSample | undefined): void {
    this.record(pointer, sample, false);
  }

  finish(pointer: number, sample: TerrainBrushSample | undefined): readonly TerrainBrushSample[] | undefined {
    const stroke = this.record(pointer, sample, true);
    if (!stroke) return undefined;
    this.end(true);
    return stroke.samples;
  }

  captureLost(pointer: number, defer: (cancel: () => void) => void): void {
    const stroke = this.active;
    if (stroke?.pointer === pointer) {
      defer(() => { if (this.active === stroke) this.cancel(pointer); });
    }
  }

  cancel(pointer?: number): void {
    if (!this.active || (pointer !== undefined && this.active.pointer !== pointer)) return;
    this.end(false);
  }

  private end(committed: boolean): void {
    const stroke = this.active;
    this.active = undefined;
    stroke?.release(committed, stroke.samples);
  }

  private record(pointer: number, sample: TerrainBrushSample | undefined, final: boolean): ActiveStroke | undefined {
    const stroke = this.active;
    if (!stroke || stroke.pointer !== pointer) return undefined;
    if (stroke.limited) return stroke;
    if (!sample) {
      this.cancel(pointer);
      return undefined;
    }
    const gap = distance(stroke.samples[stroke.samples.length - 1]!, sample);
    if (gap === 0 || (!final && gap < stroke.spacing)) return stroke;
    const stamps = stroke.stamps + Math.ceil(gap / stroke.spacing);
    if (stamps > MAX_TERRAIN_STROKE_SAMPLES) {
      stroke.limited = this.full = true;
      const reach = (MAX_TERRAIN_STROKE_SAMPLES - stroke.stamps) * stroke.spacing;
      if (reach === 0) return stroke;
      const [column, row] = stroke.samples[stroke.samples.length - 1]!;
      const along = (from: number, to: number): number => Math.floor((from * (gap - reach) + to * reach + Math.floor(gap / 2)) / gap);
      stroke.samples.push([along(column, sample[0]), along(row, sample[1])]);
      stroke.stamps = MAX_TERRAIN_STROKE_SAMPLES;
      return stroke;
    }
    stroke.stamps = stamps;
    stroke.samples.push(sample);
    return stroke;
  }
}
