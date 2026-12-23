import type {Binary64} from "@semio-tech/framework/value/ieee754";
// 🌊️ WFC 2D snapshot — the TypeScript twin of `🦀️.rs`, ported field by field from the Rust records
// (never generated). The JSON Schema leaf beside this file is normative; this mirrors it.

/** 🎨 One straight-alpha sRGB colour, 0–255 per channel. */
export type Wfc2dColor = { readonly r: number; readonly g: number; readonly b: number; readonly a: number };

/** ✏️ One path command in TILE SPACE (0..1 on both axes), externally tagged. */
export type Wfc2dPathSegment =
  | "Close"
  | { readonly Move: { readonly to: readonly [Binary64, Binary64] } }
  | { readonly Line: { readonly to: readonly [Binary64, Binary64] } }
  | { readonly Quad: { readonly ctrl: readonly [Binary64, Binary64]; readonly to: readonly [Binary64, Binary64] } }
  | { readonly Cubic: { readonly ctrl1: readonly [Binary64, Binary64]; readonly ctrl2: readonly [Binary64, Binary64]; readonly to: readonly [Binary64, Binary64] } };

/** 🖍️ One filled/stroked subpath of a vector tile. */
export type Wfc2dVectorPath = {
  readonly segments: readonly Wfc2dPathSegment[];
  readonly fill?: Wfc2dColor;
  readonly stroke?: Wfc2dColor;
  readonly strokeWidth: Binary64;
};

/** 🖼️ What a tile looks like, externally tagged. */
export type Wfc2dTileMedia =
  | "Empty"
  | { readonly Bitmap: { readonly width: number; readonly height: number; readonly palette: readonly Wfc2dColor[]; readonly pixels: string } }
  | { readonly Vector: { readonly paths: readonly Wfc2dVectorPath[] } }
  | { readonly Image: { readonly child: { readonly childId: string; readonly target: {readonly artifactId:string;readonly dialect:{readonly artifactKind:string;readonly standard:string;readonly subset:string}} } } };

/** 🀄️ One placeable tile — the WFC pattern alphabet. */
export type Wfc2dTile = { readonly id: string; readonly label?: string; readonly weight: Binary64; readonly media: Wfc2dTileMedia };

/** 📍 One position the solver must fill — a free rectangle, never a grid cell. */
export type Wfc2dSlot = {
  readonly id: string;
  readonly x: Binary64;
  readonly y: Binary64;
  readonly width: Binary64;
  readonly height: Binary64;
  readonly pinnedTileId?: string;
  /** 🚧️ The only tiles the solve may place here, ascending and unique; absent means every tile. */
  readonly allowedTileIds?: readonly string[];
};

/** 🔗 One adjacency edge between two slots, naming its relation class. */
export type Wfc2dSlotEdge = { readonly id: string; readonly fromSlotId: string; readonly toSlotId: string; readonly relation: string };

/** ⛓️ One adjacency permission between two tile ids; `relation` absent means every class. */
export type Wfc2dRule = { readonly id: string; readonly tileAId: string; readonly tileBId: string; readonly relation?: string; readonly allowed: boolean };

/** 🎯️ Which unresolved slot the solver collapses next. */
export type Wfc2dHeuristic = "weighted-entropy" | "mrv" | "scanline";

/** 🔁️ The restart schedule: `base` is the budget unit of `fixed`/`geometric`/`luby`, `factor` the growth of `geometric`. */
export type Wfc2dRestart = { readonly kind: "never" | "fixed" | "geometric" | "luby"; readonly base?: bigint; readonly factor?: number };

/** ⚙️ The persisted solver settings, authored only via `change-solver`; absent `maxBacktracks` is unlimited, `maxAttempts >= 1`. */
export type Wfc2dSolver = { readonly heuristic: Wfc2dHeuristic; readonly maxBacktracks?: bigint; readonly restart: Wfc2dRestart; readonly maxAttempts: number };

/** ⚙️ The default solver: unbounded single-attempt weighted entropy. */
export function defaultWfc2dSolver(): Wfc2dSolver {
  return { heuristic: "weighted-entropy", restart: { kind: "never" }, maxAttempts: 1 };
}

/** ✅ The canonical-shape check — the Rust `Wfc2dSolver::validate` twin; returns the refusal or `null`. */
export function wfc2dSolverRefusal(solver: Wfc2dSolver): string | null {
  const { kind, base, factor } = solver.restart;
  if (solver.heuristic !== "weighted-entropy" && solver.heuristic !== "mrv" && solver.heuristic !== "scanline") return "wfc2d solver heuristic differs / Solver-Heuristik von wfc2d weicht ab";
  if (kind !== "never" && kind !== "fixed" && kind !== "geometric" && kind !== "luby") return "wfc2d solver restart kind differs / Art des Solver-Neustarts von wfc2d weicht ab";
  if (base !== undefined && (base < 1n || base > 18446744073709551615n)) return "wfc2d solver restart base differs / Neustartbasis des wfc2d-Solvers weicht ab";
  if (!Number.isInteger(solver.maxAttempts) || solver.maxAttempts < 1 || solver.maxAttempts > 4294967295) return "wfc2d solver maxAttempts must be at least 1 / Solver-maxAttempts von wfc2d muss mindestens 1 sein";
  if (solver.maxBacktracks !== undefined && (solver.maxBacktracks < 0n || solver.maxBacktracks > 18446744073709551615n)) return "wfc2d solver maxBacktracks differs / Solver-maxBacktracks von wfc2d weicht ab";
  if (kind === "never") return base === undefined && factor === undefined ? null : "wfc2d solver restart never carries no base or factor / der wfc2d-Neustart never führt weder Basis noch Faktor";
  if (kind === "geometric") return base !== undefined && base >= 1n && factor !== undefined && Number.isFinite(factor) && factor > 1 ? null : "wfc2d solver restart geometric carries a base of at least 1 and a finite factor above 1 / der wfc2d-Neustart geometric führt eine Basis von mindestens 1 und einen endlichen Faktor über 1";
  return base !== undefined && base >= 1n && factor === undefined ? null : "wfc2d solver restart fixed and luby carry a base of at least 1 and no factor / die wfc2d-Neustarts fixed und luby führen eine Basis von mindestens 1 und keinen Faktor";
}

/** 📐️ Formats positive finite factors using fixed notation and rounds decimal ties upward, matching Rust Display. */
function solverFactorToText(value: number): string {
  const [mantissa = "", exponent = "0"] = value.toString().split("e");
  const [integer = "", fraction] = mantissa.split(".");
  if (fraction !== undefined && exponent === "0") return value.toFixed(fraction.length);
  const significant = (integer + (fraction ?? "")).replace(/0+$/u, "");
  const unit = 10n ** BigInt(Number(exponent) + integer.length - significant.length);
  return ((BigInt(value) + unit / 2n) / unit * unit).toString();
}

/** 🧾 Encodes solver settings as the six canonical fields of the SQLite projection. */
export function wfc2dSolverToText(solver: Wfc2dSolver): string {
  const refusal = wfc2dSolverRefusal(solver);
  if (refusal !== null) throw new TypeError(refusal);
  const { kind, base, factor } = solver.restart;
  return [solver.heuristic, solver.maxBacktracks, kind, base, factor === undefined ? undefined : solverFactorToText(factor), solver.maxAttempts].join(";");
}

/** 📜️ Reads the exact solver text emitted by the Rust and TypeScript SQLite projections. */
export function wfc2dSolverFromText(text: string): Wfc2dSolver {
  const fields = text.split(";");
  const [heuristic, maxBacktracks = "", kind, base = "", factor = "", maxAttempts = ""] = fields;
  if (fields.length !== 6) throw new TypeError("wfc2d solver text needs six fields / Solver-Text von wfc2d braucht sechs Felder");
  if (heuristic !== "weighted-entropy" && heuristic !== "mrv" && heuristic !== "scanline") throw new TypeError("wfc2d solver heuristic differs / Solver-Heuristik von wfc2d weicht ab");
  if (kind !== "never" && kind !== "fixed" && kind !== "geometric" && kind !== "luby") throw new TypeError("wfc2d solver restart kind differs / Art des Solver-Neustarts von wfc2d weicht ab");
  const unsigned = (value: string, digits: number) => value.length <= digits && /^(?:0|[1-9][0-9]*)$/u.test(value);
  if (!unsigned(maxAttempts, 10) || [maxBacktracks, base].some(value => value !== "" && !unsigned(value, 20))) {
    throw new TypeError("wfc2d solver integer differs / Solver-Ganzzahl von wfc2d weicht ab");
  }
  if (factor !== "" && (factor.length > 309 || !/^[1-9][0-9]*(?:\.[0-9]+)?$/u.test(factor))) {
    throw new TypeError("wfc2d solver restart factor differs / Neustartfaktor des wfc2d-Solvers weicht ab");
  }
  const solver: Wfc2dSolver = {
    heuristic,
    ...(maxBacktracks === "" ? {} : { maxBacktracks: BigInt(maxBacktracks) }),
    restart: {
      kind,
      ...(base === "" ? {} : { base: BigInt(base) }),
      ...(factor === "" ? {} : { factor: Number(factor) }),
    },
    maxAttempts: Number(maxAttempts),
  };
  if (wfc2dSolverToText(solver) !== text) throw new TypeError("wfc2d solver text is not canonical / Solver-Text von wfc2d ist nicht kanonisch");
  return solver;
}

/** 🌊️ The persisted WFC problem. Collections are kept in canonical ascending `id` order. */
export type Wfc2dSnapshot = {
  readonly schema: string;
  readonly seed: bigint;
  readonly solver: Wfc2dSolver;
  readonly slots: readonly Wfc2dSlot[];
  readonly edges: readonly Wfc2dSlotEdge[];
  readonly tiles: readonly Wfc2dTile[];
  readonly rules: readonly Wfc2dRule[];
};

export const WFC_2D_DOCUMENT_SCHEMA = "s.wfc.wfc2d";
export const WFC_2D_DEFAULT_RELATION = "adjacent";

/** 🌱️ The empty document this subset boots with. */
export function defaultWfc2dSnapshot(): Wfc2dSnapshot {
  return { schema: WFC_2D_DOCUMENT_SCHEMA, seed: 0n, solver: defaultWfc2dSolver(), slots: [], edges: [], tiles: [], rules: [] };
}

/** 🔢 The position `id` occupies in an ascending-`id` collection — the Rust `ordered_index` twin. */
export function orderedIndex<T>(items: readonly T[], id: string, key: (item: T) => string): number {
  const at = items.findIndex((item) => key(item) > id);
  return at === -1 ? items.length : at;
}

/** 🔗 Every distinct edge relation string, ascending — the model's relation universe. */
export function wfc2dRelations(snapshot: Wfc2dSnapshot): readonly string[] {
  return [...new Set(snapshot.edges.map((edge) => edge.relation))].sort();
}

/** 🧮️ Compares explicit owned media fields, including exact scalar words. */
export function wfc2dMediaEqual(a:Wfc2dTileMedia,b:Wfc2dTileMedia):boolean{
 const color=(x:Wfc2dColor|undefined,y:Wfc2dColor|undefined)=>x===undefined?y===undefined:y!==undefined&&x.r===y.r&&x.g===y.g&&x.b===y.b&&x.a===y.a;
 const point=(x:readonly[Binary64,Binary64],y:readonly[Binary64,Binary64])=>x[0].bits===y[0].bits&&x[1].bits===y[1].bits;
 const segment=(x:Wfc2dPathSegment,y:Wfc2dPathSegment):boolean=>{if(typeof x==='string'||typeof y==='string')return x===y;if('Move'in x)return'Move'in y&&point(x.Move.to,y.Move.to);if('Line'in x)return'Line'in y&&point(x.Line.to,y.Line.to);if('Quad'in x)return'Quad'in y&&point(x.Quad.to,y.Quad.to)&&point(x.Quad.ctrl,y.Quad.ctrl);return'Cubic'in y&&point(x.Cubic.to,y.Cubic.to)&&point(x.Cubic.ctrl1,y.Cubic.ctrl1)&&point(x.Cubic.ctrl2,y.Cubic.ctrl2);};
 if(typeof a==='string'||typeof b==='string')return a===b;
 if('Bitmap'in a){if(!('Bitmap'in b))return false;const x=a.Bitmap,y=b.Bitmap;return x.width===y.width&&x.height===y.height&&x.pixels===y.pixels&&x.palette.length===y.palette.length&&x.palette.every((v,i)=>color(v,y.palette[i]));}
 if('Image'in a){if(!('Image'in b))return false;const x=a.Image.child,y=b.Image.child;return x.childId===y.childId&&x.target.artifactId===y.target.artifactId&&x.target.dialect.artifactKind===y.target.dialect.artifactKind&&x.target.dialect.standard===y.target.dialect.standard&&x.target.dialect.subset===y.target.dialect.subset;}
 if(!('Vector'in b))return false;const x=a.Vector.paths,y=b.Vector.paths;return x.length===y.length&&x.every((p,i)=>{const q=y[i]!;return p.strokeWidth.bits===q.strokeWidth.bits&&color(p.fill,q.fill)&&color(p.stroke,q.stroke)&&p.segments.length===q.segments.length&&p.segments.every((v,j)=>segment(v,q.segments[j]!));});
}
