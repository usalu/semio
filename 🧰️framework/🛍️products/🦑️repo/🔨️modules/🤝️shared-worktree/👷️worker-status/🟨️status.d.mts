import type {WorkerTopologyV1} from "./🟨️topology.mjs";

/** 🗣️ A bilingual notice. */
export type WorkerStatusNoticeV1 = Readonly<{key: string; en: string; de: string}>;
/** 🧾️ One command row of `🧬️status.json`. */
export type WorkerActivityV1 = Readonly<{id: string | null; atMs: number; peer: string; verb: string | null; state: "running" | "succeeded" | "failed" | "refused" | "interrupted"; capture: "present" | "failed" | null; durationMs: number | null; exitCode: number | null}>;
/** 📊️ The status snapshot of `🧬️status.json`. */
export type WorkerStatusV1 = Readonly<{version: 1; observedAtMs: number; origin: string | null; components: Readonly<{replica: WorkerComponentV1; buildAgent: WorkerComponentV1; mesh: WorkerComponentV1 & Readonly<{port: number}>}>; active: number; total: number; activity: readonly WorkerActivityV1[]}>;
/** 🧩️ The state of one component. */
export type WorkerComponentV1 = Readonly<{state: "running" | "stopped" | "missing"; atMs: number | null}>;
/** 🔎️ The activity filter of `🧬️service.json`. */
export type WorkerActivityFilterV1 = Readonly<{peer?: string; verb?: string; state?: string; sinceMs?: number; untilMs?: number; text?: string}>;
/** 📼️ One transcript of `🧬️transcript.json`. */
export type WorkerTranscriptV1 = Readonly<{version: 1; id: string; peer: string; atMs: number; finishedAtMs: number; durationMs: number; command: string; exitCode: number; stdout: string; stderr: string}>;
/** ⏱️ The rules of the service. */
export type WorkerStatusPolicyV1 = Readonly<{replicaFreshMs: number; buildAgentFreshMs: number; meshFreshMs: number; meshPort: number; watchMs: number; tailBytes: number; limit: number; maximumLimit: number; searchTranscripts: number; drainMs: number; backoffMs: number; backoffMaximumMs: number; stableMs: number; probeMs: number; watchBacklogBytes: number; watchStalledMilliseconds: number; watchMinimumIntervalMilliseconds: number; residentBudgetMegabytes: number; residentCheckMilliseconds: number; recycleExitCode: number}>;

/** 🏷️ The service names per platform. */
export const workerStatusServiceV1: Readonly<{macos: string; linux: string; windows: string}>;
/** ⏱️ The rules of the service. */
export const workerStatusPolicyV1: WorkerStatusPolicyV1;
/** 💬️ One bilingual notice of the service. */
export function workerStatusNoticeV1(key: string, values?: Readonly<Record<string, string | number>>): WorkerStatusNoticeV1;
/** 📂️ The per-account mesh directory. */
export function workerStatusMeshDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: string): string;
/** 📁️ The owner-only folder of the service. */
export function workerStatusDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: string): string;
/** 🔌️ The local interface of the service. */
export function workerStatusSocketV1(environment?: Readonly<Record<string, string | undefined>>, platform?: string): string;
/** 🧮️ Projects the gate journals into command rows, newest first. */
export function projectActivityV1(starts: readonly unknown[], completed: readonly unknown[], alive: (pid: number, atMs: number) => boolean): WorkerActivityV1[];
/** 📜️ The JSON lines of the tail of a journal. */
export function readJournalTailV1(file: string, bytes?: number): Record<string, unknown>[];
/** 💓️ Whether a process lives and started no later than `atMs`. */
export function processAliveV1(pid: number, atMs: number, platform?: string, nowMs?: number, ports?: Readonly<{start?: (pid: number, platform: NodeJS.Platform) => number | undefined; table?: (program: string, args: readonly string[], options: object) => Readonly<{status: number | null; stdout: string}>; later?: Set<string>}>): boolean;
/** 🔎️ Keeps the rows that match every given filter. */
export function filterActivityV1(rows: readonly WorkerActivityV1[], filter?: WorkerActivityFilterV1, transcript?: (id: string) => WorkerTranscriptV1 | null, policy?: WorkerStatusPolicyV1): WorkerActivityV1[];
/** 📼️ The stored transcript of `id`, or null. */
export function readTranscriptV1(meshDirectory: string, id: unknown): WorkerTranscriptV1 | null;
/** 📊️ The status snapshot of this worker. */
export function readWorkerStatusV1(input: Readonly<{worktree: string; meshDirectory: string; nowMs?: number; limit?: number; filter?: WorkerActivityFilterV1; alive?: (pid: number, atMs: number) => boolean; policy?: WorkerStatusPolicyV1}>): WorkerStatusV1;
/** ✅️ The reason a request is refused, undefined when valid. */
export function workerStatusRequestErrorV1(request: unknown): string | undefined;
/** 🔐️ The digest of this implementation. */
export function workerStatusImplementationV1(): string;
/** 🚦️ The environment of the service definitions that keeps the service out of the host capacity admission. */
export const workerStatusAdmissionV1: Readonly<{environment: Readonly<Record<string, string>>}>;
/** ⌛️ The wait policy of the lifecycle (`🧬️service.json#/$defs/lifecycle`). */
export const workerStatusLifecycleV1: Readonly<{answerMilliseconds: number; pollMilliseconds: number; attempts: number; backoffMilliseconds: number; retryAnswerMilliseconds: number; lifeMilliseconds: number; progressMilliseconds: number}>;
export function workerStatusFreshV1(identity: Readonly<{draining: boolean; startedAtMs: number}> | null | undefined, sinceMs?: number): boolean;
export function settleWorkerStatusV1<T extends Readonly<{draining: boolean; startedAtMs: number}>>(ports: Readonly<{identity: () => Promise<T | undefined>; sleep: (milliseconds: number) => Promise<void>}>, options?: Readonly<{gone?: boolean; sinceMs?: number; answerMilliseconds?: number}>): Promise<T | undefined>;

/** 🔁️ Starts the service with `start(attempt)` and waits for a fresh answer, starting again after a doubling backoff up to the attempts of the lifecycle policy. */
export function bootWorkerStatusV1<T extends Readonly<{draining: boolean; startedAtMs: number}>>(ports: Readonly<{identity: () => Promise<T | undefined>; sleep: (milliseconds: number) => Promise<void>}>, start: (attempt: number) => string | Promise<string>, options?: Readonly<{sinceMs?: number}>): Promise<Readonly<{identity: T | undefined; trouble: string}>>;
/** 📞️ Sends one request and collects the answer lines. */
export function workerStatusRequestV1(socket: string, request: Readonly<Record<string, unknown>>, options?: Readonly<{signal?: AbortSignal; timeoutMs?: number; stop?: (line: any) => boolean}>): Promise<any[]>;
/** 🍎️ Whether this process runs in a graphical session. */
export function graphicalSessionV1(platform?: string, environment?: Readonly<Record<string, string | undefined>>): boolean;
/** 🛎️ Runs the worker status service until it drains or `signal` aborts. */
export function serveWorkerStatusV1(input: Readonly<{socket?: string; worktree: string; meshDirectory?: string; client?: string; signal?: AbortSignal; environment?: Readonly<Record<string, string | undefined>>; log?: (notice: WorkerStatusNoticeV1) => void; graphical?: () => boolean; policy?: WorkerStatusPolicyV1; resident?: () => number; label?: string}>): Promise<number>;
/** 🪣️ What a watch connection gets: send, hold or close, and its stall state. */
export function decideWatchBacklogV1(policy: WorkerStatusPolicyV1, input: Readonly<{backlogBytes: number; stalledSinceMs: number; nowMs: number}>): Readonly<{action: "send" | "hold" | "close"; stalledSinceMs: number}>;
/** ♻️ Whether a service of this resident size keeps running or is recycled. */
export function decideResidentV1(policy: WorkerStatusPolicyV1, megabytes: number): "keep" | "recycle";
export type {WorkerTopologyV1};
