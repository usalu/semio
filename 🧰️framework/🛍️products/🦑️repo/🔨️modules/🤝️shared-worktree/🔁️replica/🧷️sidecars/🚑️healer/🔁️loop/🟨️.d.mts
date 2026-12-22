/** 🩺️ Declares the loop rule of the healer for its TypeScript consumers; the script itself stays a plain `.mjs`. */
export type HealLoopRowV1 = Readonly<Record<string, any>>;
export type HealLoopStateV1 = "ok" | "loop-stopped" | "roles-off" | "restart-ineffective" | "replica-exhausted" | "replica-stuck-starting" | "recovery-failed" | "sync-paused" | "sync-ineffective" | "silent-gate-down" | "silent-host-off" | "silent-unmeshed" | "silent-unknown" | "sync-held" | "consent-pending" | "start-hung" | "start-hang-limit";
export type HealLoopActionV1 = "none" | "wait" | "restart-ready" | "restart-replica" | "sync-on" | "operator";
export type HealLoopVerdictV1 = Readonly<{ state: HealLoopStateV1; action: HealLoopActionV1; report: boolean; attempts: number; params: Readonly<Record<string, string | number>> }>;
export type HealLoopStepV1 = Readonly<{ peer: string; action: "restart-ready" | "restart-replica" | "sync-on" | "operator"; state: HealLoopStateV1; notice: Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>; args: readonly string[] }>;
/** 🧬️ The loop schema. */
export const healLoopSchemaV1: HealLoopRowV1;
/** 📐️ The loop policy. */
export const healLoopPolicyV1: HealLoopRowV1;
/** 🗣️ A typed loop notice of a state, both languages filled in. */
export function healLoopNoticeV1(state: string, params?: Readonly<Record<string, unknown>>): Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>;
/** 🕳️ The silent state of a peer the mesh did not answer. */
export function healLoopSilentStateV1(unmeshed: boolean | undefined, failure: unknown): HealLoopStateV1;
/** 🩺️ The verdict on one peer. */
export function healLoopVerdictV1(input: HealLoopRowV1, policy?: HealLoopRowV1): HealLoopVerdictV1;
/** 🚦️ What the answer of the gate verb `restart-ready` is for the memory: `roles-off` with the switch, or an ordinary `attempt`. */
export function healLoopRestartOutcomeV1(detail: unknown): Readonly<{ event: "roles-off"; switch: string }> | Readonly<{ event: "attempt"; switch: null }>;
/** 🧾️ The memory record after one event of a step. */
export function healLoopMemoryV1(previous: HealLoopRowV1 | null | undefined, input: Readonly<{ peer: string; healer: string; state: string; nowMs: number; event: "attempt" | "roles-off" | "report"; switch?: string }>): HealLoopRowV1;
/** 🗂️ The memory file of a peer below the store. */
export function healLoopFileV1(storeRoot: string, peer: string): string;
/** 📖️ Reads the memory record of a peer. */
export function healLoopReadV1(storeRoot: string, peer: string): HealLoopRowV1 | null;
/** ✍️ Replaces or removes (`null`) the memory record of a peer. */
export function healLoopWriteV1(storeRoot: string, peer: string, record: HealLoopRowV1 | null): void;
/** 🔭️ The evidence of the store for one peer. */
export function healLoopEvidenceV1(storeRoot: string, origin: string, nowMs: number, statusWallMs?: number | null): Readonly<{ readyAgeMs: number | null; beatAgeMs: number | null; lastHeardMs: number | null }>;
/** 🗺️ The verdicts of one round. */
export function healLoopRowsV1(input: HealLoopRowV1, policy?: HealLoopRowV1): readonly Readonly<{ peer: string; verdict: HealLoopVerdictV1 }>[];
/** 🗺️ The steps of one round. */
export function healLoopPlanV1(input: HealLoopRowV1, policy?: HealLoopRowV1): readonly HealLoopStepV1[];
