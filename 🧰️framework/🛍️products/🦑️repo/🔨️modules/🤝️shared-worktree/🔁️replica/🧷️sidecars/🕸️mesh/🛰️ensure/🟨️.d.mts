/** 🛰️ Declares the ensure rules of the mesh for TypeScript consumers; the module itself stays a plain `.mjs` that runs without a build step. */
export type MeshEnsureRowV1 = Readonly<Record<string, any>>;
/** 🔢️ The gate version a `mesh.mjs` text declares; 0 without one. */
export function meshEnsureGateVersionV1(text: string | undefined, policy: MeshEnsureRowV1): number;
/** 🚦️ What a machine does about its mesh: `unknown`, `ready`, `running`, `recent` or `run`. */
export function meshEnsureDecisionV1(facts: MeshEnsureRowV1, policy: MeshEnsureRowV1): "unknown" | "ready" | "running" | "recent" | "run";
/** 🧲️ The digest of the newest store snapshot that carries a complete, hash-verified mesh program; `null` when none does. */
export function meshEnsurePickV1(candidates: readonly MeshEnsureRowV1[], policy: MeshEnsureRowV1): string | null;
