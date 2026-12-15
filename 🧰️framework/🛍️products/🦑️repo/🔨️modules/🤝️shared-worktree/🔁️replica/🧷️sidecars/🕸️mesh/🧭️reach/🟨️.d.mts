/** 🧭️ Declares the reach rules of the mesh for TypeScript consumers; the module itself stays a plain `.mjs` that runs without a build step. */
export type MeshReachRowV1 = Readonly<Record<string, any>>;
/** 🧪️ The cause of one peer (`parked`, `never-enrolled`, `stale-entry`, `reachable`, `sshd-off`, ...). */
export function meshReachCauseV1(row: MeshReachRowV1, nowMs: number, policy: MeshReachRowV1): string;
/** 🗺️ One row per origin other than `self`: cause and fix. */
export function meshReachMatrixV1(input: MeshReachRowV1): MeshReachRowV1[];
/** 📮️ The addresses to try, the last good one first. */
export function meshAddressUnionV1(entry: MeshReachRowV1, store: MeshReachRowV1 | undefined, policy: MeshReachRowV1, lastOk?: string): string[];
/** ⏱️ The next probe time with back-off. */
export function meshProbeNextV1(input: MeshReachRowV1): number;
/** 🕰️ The connect timeout in seconds of an attempt. */
export function meshConnectTimeoutV1(attempt: number, policy: MeshReachRowV1): number;
/** 🚪️ The steps a machine still needs to enrol. */
export function meshEnrolPlanV1(facts: MeshReachRowV1): string[];
/** 🔊️ Whether the received bytes start with an ssh identification line. */
export function meshBannerOkV1(received: string): boolean;
/** 🪜️ One step of the self-check of the own listener. */
export function meshSelfCheckStepV1(state: MeshReachRowV1, ok: boolean, nowMs: number, policy: MeshReachRowV1): Readonly<{ state: MeshReachRowV1; action: string }>;
/** 🚦️ The scheduling lines of the service definition of a platform. */
export function meshServicePriorityV1(platform: string, policy: MeshReachRowV1): string;
/** 🧾️ The bytes a roster entry is signed over. */
export function meshEntryBodyV1(entry: MeshReachRowV1): string;
/** ✍️ The Ed25519 signature (base64url) of an entry by a PKCS8 base64url private key. */
export function meshEntrySignV1(entry: MeshReachRowV1, privateKey: string): string;
/** 🔏️ Whether the signature of an entry holds for an SPKI base64url public key. */
export function meshEntryVerifyV1(entry: MeshReachRowV1, publicKey: string | undefined): boolean;
/** 🛂️ Whether an entry may be used. */
export function meshEntryAdmittedV1(facts: Readonly<{ signed: boolean; verified: boolean }>, nowMs: number, policy: MeshReachRowV1): boolean;
/** 🩹️ The paths of `wanted` that `present` lacks. */
export function meshClosureMissingPathsV1(wanted: readonly string[], present: readonly string[]): string[];
