export const MAX_BREP_TOPOLOGY_BYTES: number;
export type Coordinates = [number, number, number];
export type Coordinates2 = [number, number];
export interface Frame { origin: Coordinates; x: Coordinates; y: Coordinates; z: Coordinates }
export type Curve3 = { kind: "line"; origin: Coordinates; direction: Coordinates } | { kind: "circle"; frame: Frame; radius: number } | { kind: "ellipse"; frame: Frame; majorRadius: number; minorRadius: number };
export type Curve2 = { kind: "line"; origin: Coordinates2; direction: Coordinates2 } | { kind: "circle"; center: Coordinates2; radius: number } | { kind: "ellipse"; center: Coordinates2; xAxis: Coordinates2; majorRadius: number; minorRadius: number };
export type Surface = { kind: "plane"; frame: Frame } | { kind: "cylinder"; frame: Frame; radius: number } | { kind: "cone"; frame: Frame; halfAngle: number } | { kind: "sphere"; frame: Frame; radius: number } | { kind: "torus"; frame: Frame; majorRadius: number; minorRadius: number };
export interface Vertex { position: Coordinates; tolerance: number; label: string }
export interface Edge { kind?: "collapsed"; curve: number; range: [number, number]; start: number; end: number; tolerance: number; label: string }
export interface Coedge { edge: number; forward: boolean; pcurve: number; range: [number, number] }
export interface Loop { coedges: Coedge[] }
export interface Face { surface: number; outer: number; inners: number[]; flipped: boolean; tolerance: number; label: string }
export interface Shell { faces: number[]; label: string }
export interface Solid { outer: number; inners: number[]; label: string }
export interface SolidTopology { format: "SEMIO_brep"; version: 2; vertices: Vertex[]; curves3: Curve3[]; curves2: Curve2[]; surfaces: Surface[]; edges: Edge[]; loops: Loop[]; faces: Face[]; shells: Shell[]; solids: Solid[] }
export const MAX_BREP_TOPOLOGY_BYTES: number;
/** 📦️ Validates shape, references and ownership; analytic geometry requires separate checks. */
export function readTopology(value: unknown): SolidTopology;
/** 🎟️ Admits bounded topology text without asserting geometric validity. */
export function admitTopology(text: string): { topologyAdmitted: true; geometryCertified: false };
