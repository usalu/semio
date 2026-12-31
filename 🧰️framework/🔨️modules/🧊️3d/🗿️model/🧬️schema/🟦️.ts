/** 🗿️ Typed twin of `🧬️schema/🔣️.json` (`semio.model/v1`): the domain-neutral, engine-neutral 3D model.
 *
 * Schema-first — `🔣️.json` is the single source of truth; this module restates every `$defs` entry under the same name with `readonly` fields. No runtime dependency.
 *
 * Frame (normative): right-handed, +Y up, +Z ahead (front of the asset), +X the asset's left; metres, radians, quaternions `[x, y, z, w]`, column-major 4x4 matrices.
 * Solids live in the local frame of their node; a procedural document carries solids and no meshes, a resolved one carries meshes and no solids.
 *
 * @see 🧬️schema/🔣️.json — the normative contract
 */

/** 🏷️ A kebab-case identifier, unique within its scope. */
export type Slug = string;
/** 🌍️ A human-readable text in every supported language; there is no default language. */
export type Text = { readonly en: string; readonly de: string };
/** 📐️ Two numbers. */
export type Vec2 = readonly [number, number];
/** 📍️ Three numbers. */
export type Vec3 = readonly [number, number, number];
/** 🎲️ Four numbers; a quaternion is `[x, y, z, w]`. */
export type Vec4 = readonly [number, number, number, number];
/** 🧮️ Column-major 4x4 matrix. */
export type Mat4 = readonly [number, number, number, number, number, number, number, number, number, number, number, number, number, number, number, number];
/** 🔁️ Optional translation, rotation quaternion and scale; absent = identity. */
export type TransformPatch = { readonly translation?: Vec3; readonly rotation?: Vec4; readonly scale?: Vec3 };

/** 🦴️ The mechanism of a node: limits in rad or m about a node-local axis; `spherical` limits the swing cone half angle with `max` and the twist about `axis` with `twistMin`/`twistMax`; `euler-zyx` limits intrinsic ZYX angles with `minAngles`/`maxAngles` in x, y, z order. */
export type Joint = { readonly type: "fixed" | "revolute" | "prismatic" | "spherical" | "euler-zyx" | "free"; readonly axis: Vec3; readonly minAngles?: Vec3; readonly maxAngles?: Vec3; readonly min?: number; readonly max?: number; readonly twistMin?: number; readonly twistMax?: number };
/** 🧱️ A transform node; parents precede children. */
export type Node = { readonly id: Slug; readonly parent: Slug | null; readonly translation: Vec3; readonly rotation: Vec4; readonly scale: Vec3; readonly joint?: Joint; readonly mesh?: Slug; readonly skin?: Slug; readonly tags?: readonly Slug[] };
/** ♻️ The k-th copy applies the step k times. */
export type Repeat = { readonly count: number; readonly translation?: Vec3; readonly rotationAxis?: Vec3; readonly rotationRad?: number; readonly origin?: Vec3 };
/** 🫧️ The outline shell of a solid: a back-facing copy in `material`, every vertex pushed `offsetM` metres along its vertex normal, wound inward, on the same node or joints (portable glTF and FBX core: a second primitive, culled by the normal back-face rule, in an unlit material). */
export type Shell = { readonly material: Slug; readonly offsetM: number };
/** 🧩️ The properties every solid shares. */
type SolidBase = { readonly id: Slug; readonly node: Slug; readonly material: Slug; readonly shell?: Shell; readonly tags?: readonly Slug[]; readonly transform?: TransformPatch; readonly repeat?: Repeat; readonly weights?: readonly { readonly node: Slug; readonly weight: number }[] };
/** 📦️ A centred box with optionally rounded edges. */
export type BoxSolid = SolidBase & { readonly kind: "box"; readonly size: Vec3; readonly cornerRadius?: number };
/** 🥚️ A centred ellipsoid. */
export type EllipsoidSolid = SolidBase & { readonly kind: "ellipsoid"; readonly radii: Vec3 };
/** 💊️ The hull of two spheres. */
export type CapsuleSolid = SolidBase & { readonly kind: "capsule"; readonly p0: Vec3; readonly p1: Vec3; readonly r0: number; readonly r1: number; readonly lateralScale?: number };
/** 🌀️ A profile [axial, radial] revolved about an axis through origin. A first point equal to the last closes a loop (shell, wall, bead, ring: the enclosed body); an open profile is always closed through the axis (a filled body, never a shell), see `revolveClosure`. */
export type RevolveSolid = SolidBase & { readonly kind: "revolve"; readonly profile: readonly Vec2[]; readonly axis: Vec3; readonly origin: Vec3; readonly sweepRad?: number; readonly lateralScale?: number; readonly segments?: number };
/** 🏗️ A polygon with holes extruded between two plane coordinates, optionally tapered: `taperTo` = [scale at `from`, scale at `to`] about the area centroid of the outer ring, never a scale along u and v; [1, 0] is a pyramid with its apex at `to`, equal factors are no taper. */
export type ExtrudeSolid = SolidBase & { readonly kind: "extrude"; readonly profile: readonly Vec2[]; readonly holes?: readonly (readonly Vec2[])[]; readonly plane: "xy" | "yz" | "zx"; readonly from: number; readonly to: number; readonly taperTo?: Vec2 };
/** 🧅️ One superelliptic loft section: with `rotation` it lies in the x, y plane of that rotation (absolute), without it perpendicular to the loft path tangent (x = node X projected perpendicular, fallback Z; y = tangent x x). */
export type LoftSection = { readonly at: Vec3; readonly rx: number; readonly ry: number; readonly exponent?: number; readonly rotation?: Vec4 };
/** 🧵️ Superelliptic sections lofted in order of travel; the skin is always oriented outward whatever the order, the bends and the handedness of a section rotation. `segments` fixes the vertices of every ring instead of the quality rule (a tube thinner than any viewer resolves needs no more). */
export type LoftSolid = SolidBase & { readonly kind: "loft"; readonly sections: readonly LoftSection[]; readonly capStart: boolean; readonly capEnd: boolean; readonly segments?: number };
/** 🧊️ Procedural declarative geometry in the node-local frame. */
/** 🪨️ One or more closed triangular shells indexed into unique local vertices, each wound outward and free of crossings with itself; the shells may overlap like separate solids (a sprig of leaves is one solid); shaded smoothly, or with `creaseDeg` (0 to 180) with a sharp edge wherever two faces meet at a larger angle. */
export type PolyhedronSolid = SolidBase & { readonly kind: "polyhedron"; readonly vertices: readonly Vec3[]; readonly triangles: readonly (readonly [number, number, number])[]; readonly creaseDeg?: number };

export type Solid = BoxSolid | EllipsoidSolid | CapsuleSolid | RevolveSolid | ExtrudeSolid | LoftSolid | PolyhedronSolid;
/** 🧬️ Provenance range: the solid `id` and the index range `[first, first + count)` of the primitive it produced. */
export type PrimitiveSolid = { readonly id: Slug; readonly first: number; readonly count: number };
/** 🔺️ Triangle or line geometry; `joints`/`weights` carry four influences per vertex (skin joint index), `colors` are rgba; `solids` (optional) says which solid produced which contiguous index range, in solid order, covering all indices. */
export type Primitive = { readonly mode: "triangles" | "lines"; readonly material: Slug; readonly positions: readonly number[]; readonly normals?: readonly number[]; readonly colors?: readonly number[]; readonly joints?: readonly number[]; readonly weights?: readonly number[]; readonly indices: readonly number[]; readonly solids?: readonly PrimitiveSolid[]; readonly shell?: boolean };
/** 🕸️ A set of primitives. */
export type Mesh = { readonly id: Slug; readonly primitives: readonly Primitive[] };
/** 🩻️ Joint nodes and their inverse bind matrices. */
export type Skin = { readonly id: Slug; readonly joints: readonly Slug[]; readonly inverseBind: readonly Mat4[] };
/** 🎨️ A physically based or unlit surface. */
export type Material = { readonly id: Slug; readonly title: Text; readonly baseColor: Vec4; readonly metallic: number; readonly roughness: number; readonly emissive: Vec3; readonly alphaMode: "opaque" | "blend"; readonly doubleSided: boolean; readonly unlit: boolean };
/** 🎭️ A named look of one geometry: material id to material id. */
export type Variant = { readonly id: Slug; readonly title: Text; readonly bindings: { readonly [materialId: Slug]: Slug } };
/** 🎞️ A named set of mesh-carrying nodes over the one shared skeleton; a node listed in several scenes shares its solids and meshes, a bone with different solids per scene has one identity child node per scene. Without scenes the document is one implicit scene of every node that carries a solid or a mesh. */
export type Scene = { readonly id: Slug; readonly title: Text; readonly nodes: readonly Slug[]; readonly tags?: readonly Slug[] };
/** 🧍️ Node transform overrides. */
export type Pose = { readonly id: Slug; readonly title: Text; readonly nodes: { readonly [nodeId: Slug]: TransformPatch } };
/** 🎞️ One animated property over the time table of its animation: `keys` are strictly increasing indices into {@link Animation.times}, `values` hold 3 numbers per key (translation, scale, emissive) or 4 (rotation quaternion, baseColor). Between two keys the value is interpolated linearly (a rotation spherically along the short arc), a `step` track holds it. A key is present only where linear interpolation of the neighbouring keys would miss the tolerance of the sampler (see `🎞️keys`); `cycleTranslation` adds this displacement once per completed loop to a node translation track. */
export type Track = {
  readonly target: { readonly node: Slug; readonly path: "translation" | "rotation" | "scale" } | { readonly material: Slug; readonly path: "baseColor" | "emissive" };
  readonly interpolation: "step" | "linear";
  readonly cycleTranslation?: readonly [number, number, number];
  readonly keys: readonly number[];
  readonly values: readonly number[];
};
/** 🎬️ A clip: its time table (every key time of every track once, strictly increasing), its tracks and its events. */
export type Animation = { readonly id: Slug; readonly title: Text; readonly durationS: number; readonly loop: boolean; readonly times: readonly number[]; readonly tracks: readonly Track[]; readonly events: readonly { readonly t: number; readonly id: Slug }[] };
/** 📚️ A neutral 3D model. */
export type ModelDocument = {
  readonly $schema?: string;
  readonly version: "semio.model/v1";
  readonly id: Slug;
  readonly title: Text;
  readonly provenance?: { readonly generator?: string; readonly source?: string; readonly notes?: readonly Text[] };
  readonly nodes: readonly Node[];
  readonly scenes?: readonly Scene[];
  readonly solids: readonly Solid[];
  readonly meshes: readonly Mesh[];
  readonly skins: readonly Skin[];
  readonly materials: readonly Material[];
  readonly variants: readonly Variant[];
  readonly poses: readonly Pose[];
  readonly animations: readonly Animation[];
};
/** 🎚️ Tessellation quality: maximum chord deviation in metres and the segment bounds of one full circle; `round` is the floor of the circles that are large enough to be seen as round: a full circle whose radius exceeds `round.radiusM` never has fewer than `round.segments` segments (still at most `maxSegments`). */
export type Quality = { readonly chordM: number; readonly minSegments: number; readonly maxSegments: number; readonly round?: { readonly radiusM: number; readonly segments: number } };
/** 🩺️ One validation or pose finding; `path` is a JSON pointer into the document. */
export type Issue = { readonly severity: "error" | "warning"; readonly code: string; readonly path: string; readonly message: Text };

/** ⏱️ Progress and cancellation of one expensive operation: a behavioural interface, not data. `🔣️.json` names it in `$defs.Operation` for documentation only (functions are not JSON); no document ever contains one. `cancelled()` is polled at a bounded interval inside hot loops and a true answer ends the operation with a `CancelledError` and no partial result. */
export interface Operation {
  report(fraction: number): void;
  cancelled(): boolean;
}
