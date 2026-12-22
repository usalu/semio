/** 🩺️ Declares the healer script for its TypeScript consumers (tests and the sidecar host); the script itself stays a plain `.mjs` so it runs without a type step. */
export type HealRowV1 = Readonly<Record<string, any>>;
/** 📐️ The healer schema document. */
export const healSchemaV1: HealRowV1;
/** 📐️ The healer policy (`Policy` of the schema). */
export const healPolicyV1: HealRowV1;
/** 🗣️ A typed healer notice, both languages filled in. */
export function healNoticeV1(key: string, params?: Readonly<Record<string, unknown>>): Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>;
/** 🎯️ The healers assigned to a peer, by rendezvous hashing. */
export function healAssigneesV1(target: string, healers: readonly string[], count: number): string[];
/** 🎫️ The verdict on the lease of a peer: `acquire`, `renew` or `held`. */
export const healLeaseVerdictV1: (lease: Readonly<{ untilMs: number; holder: string }> | null, nowMs: number, self: string) => "acquire" | "renew" | "held";
/** 🩺️ The plan of one round: for every assigned peer the first applicable action. */
/** 🪢️ The age in ms of the health record of a wedged replica (process alive, health stale, no fresh beat), else `null`. */
export function healWedgedV1(status: HealRowV1 | null | undefined, rule?: HealRowV1): number | null;

/** 🧾️ The failure text of a failed verb call: the notice of the gate, else the stderr tail, else the exit status with what is missing; never empty. */
export function healCallFailureV1(outcome: HealRowV1): string;

/** ⏳️ The start hang phase of a peer (one of `startHangPhases`), `null` for any other state. */
export function healStartHangV1(status: unknown, policy?: HealRowV1): string | null;
export function healPlanV1(input: HealRowV1, policy?: HealRowV1, mesh?: HealRowV1): HealRowV1[];
/** 🗂️ The store paths of the healer below `<store>/v1/fleet/heal`. */
export function healStorePathsV1(storeRoot: string): Readonly<{ root: string; lease: (peer: string) => string; audit: (healer: string) => string }>;
/** 🎫️ Takes the lease of a peer for an action. */
export function healAcquireLeaseV1(storeRoot: string, peer: string, self: string, action: string, nowMs?: number, policy?: HealRowV1, settleMs?: number): Promise<HealRowV1 & { readonly ok: boolean; readonly holder?: string }>;
/** 🎫️ Releases the lease of a peer when the token is the holder's. */
/** 📒️ Appends one audit row to the audit file of the named healer in the store; a failing write is ignored. */
export function healAuditFileV1(storeRoot: string, name: string, row: HealRowV1): void;
/** 🔄️ The receive-only rebaseline of the origins that keep re-asserting older content: the audited rows of the round. */
export function healRebaselineOffendersV1(input: HealRowV1): Promise<readonly HealRowV1[]>;
/** 🩹️ One manual round of the held release, the restore and the rebaseline of the offenders; resolves to the exit code. */
export function healHeldReleaseOnceV1(dryRun?: boolean, environment?: Readonly<Record<string, string | undefined>>): Promise<number>;
export function healReleaseLeaseV1(storeRoot: string, peer: string, token: string): void;
/** 📒️ Appends one audit row locally and to the healer's own audit file in the store. */
export function healAuditV1(storeRoot: string, directory: string, row: HealRowV1): void;
/** 🕰️ The history of the own audit: the last start per peer and action, and the number of actions started in the last hour. */
export function healHistoryV1(directory: string, nowMs?: number, storeRoot?: string, auditRows?: number): Readonly<{ history: Readonly<Record<string, number>>; hourCount: number; refused: Readonly<Record<string, number>> }>;
/** 📌️ The pinned code snapshot a peer adopts, `null` when there is none. */
export function healPinnedV1(storeRoot: string, nowMs?: number, stableMs?: number): string | null;
/** 🥾️ The boot program version of a snapshot, or `null`. */
export function healPinnedBootVersionV1(storeRoot: string, digest: string | null): number | null;
/** 📦️ Whether and why a peer adopts the pinned snapshot: `stuck`, `boot` or `null`. */
export function healAdoptVerdictV1(target: HealRowV1, pinned: string | null, pinnedBootVersion: number | null, rule?: HealRowV1): "stuck" | "boot" | null;
/** 📣️ Sends wake-on-LAN magic packets; resolves to whether each was sent. */
export function healWakeV1(macs: readonly string[]): Promise<boolean[]>;
/** 🧾️ The origins the fleet enrolled, with the ages of their attestation and hybrid clock (`null` without one). */
export function healEnrolledV1(storeRoot: string, nowMs?: number, mesh?: HealRowV1): Readonly<{ originId: string; shapeRefused: boolean; digest: string | null; attestAgeMs: number | null; clockAgeMs: number | null; activity: Readonly<{ ageMs: number; stalledMs: number }> | null }>[];
export function healActivityV1(activity: unknown, origin: string, nowMs: number): Readonly<{ ageMs: number; stalledMs: number }> | null;
export function healProgressingV1(activity: Readonly<{ ageMs: number; stalledMs: number }> | null | undefined, limitMs: number): boolean;
/** 🕳️ The enrolled origins the mesh cannot reach, with the reason. */
export function healUnmeshedV1(enrolled: readonly HealRowV1[], roster: readonly HealRowV1[], nowMs: number, policy?: HealRowV1): (HealRowV1 & { readonly originId: string; readonly reason: string })[];
/** 🩺️ The restarts through the store for the unmeshed origins assigned to `self`. */
export function healDirectPlanV1(input: HealRowV1, policy?: HealRowV1): HealRowV1[];
/** 📜️ Writes the directed restart order of the boot stage; resolves to the sequence. */
export function healDirectModeV1(ageMs: number | null, policy?: HealRowV1, behind?: boolean): "restart" | "rebaseline" | "adopt-store";
export function healDirectV1(storeRoot: string, peer: string, by: string, nowMs: number, reason: string, policy?: HealRowV1, mode?: "restart" | "rebaseline" | "adopt-store"): number;
/** 🔁️ One healer round of this machine: the audited rows, the probed targets and the unmeshed origins. */
export function healRoundV1(input: HealRowV1): Promise<Readonly<{ rows: readonly HealRowV1[]; targets: readonly HealRowV1[]; unmeshed: readonly HealRowV1[] }>>;
/** 🚑️ The sidecar entry: runs the healer loop until it is stopped; resolves to its exit code. */
export function healSidecarV1(environment?: Readonly<Record<string, string | undefined>>): Promise<number>;
export function healFaultsV1(storeRoot: string, nowMs?: number, maxAgeMs?: number): readonly Readonly<{ peer: string; count: number; notice: HealRowV1 }>[];
export function healCollectBlockedV1(result: HealRowV1): string;
/** 📉️ The bounded summary of a collect result kept in a failed audit row. */
export function healCollectSummaryV1(result: HealRowV1): HealRowV1;
/** 🧭️ How long the loop of a daemon made no progress by its own `activity.json`, `null` when there is none or it is not of this origin. */
export function healStalledV1(activity: unknown, origin: string): number | null;
/** 🏷️ What kind of code a pinned snapshot is: `script`, `native` or `unknown`. */
export function healDigestKindV1(storeRoot: string, digest: string | null): "script" | "native" | "unknown";
/** 🧱️ Whether the boot stage of a peer refused the last order because of its shape. */
export function healShapeRefusedV1(order: unknown, outcome: unknown): boolean;
/** 🧾️ The text of a failed provisioning round: the message and the first stack frame that names a file, at most 300 characters. */
export function healFailureTextV1(error: unknown): string;
