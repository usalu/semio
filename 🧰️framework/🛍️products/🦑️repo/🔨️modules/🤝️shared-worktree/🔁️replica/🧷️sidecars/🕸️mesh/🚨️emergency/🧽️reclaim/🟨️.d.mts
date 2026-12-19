import type {EmergencyPortsV1} from "../🟨️.d.mts";
export type ReclaimSnapshotsPolicyV1 = Readonly<{ command: string; mount: string; urgency: number; minimumBytes: number; maximumBytes: number; milliseconds: number }>;
export type ReclaimOverlayVolumePolicyV1 = Readonly<{ directory: string; images: readonly string[]; lock: string; identities: readonly string[]; helpers: readonly string[]; milliseconds: number; graceMilliseconds: number; detachMilliseconds: number }>;
export type ReclaimRustContentsPolicyV1 = Readonly<{ partition: readonly string[]; mounted: string; trees: readonly Readonly<{ id: string; directory: readonly string[] }>[]; idleMilliseconds: number; scanMilliseconds: number }>;
export type ReclaimPolicyV1 = Readonly<{ nativeRoot: string; leaseResourcePrefix: string; rustContents: ReclaimRustContentsPolicyV1; snapshots: ReclaimSnapshotsPolicyV1; overlayVolume: ReclaimOverlayVolumePolicyV1; caches: readonly Readonly<{ id: string; path: readonly string[]; platforms?: readonly string[]; en: string; de: string }>[]; cacheAgeMilliseconds: number; reclaimMilliseconds: number; sizeMilliseconds: number; sizeKeptMilliseconds: number; setup?: Readonly<{ name: string; origin: string; days: number; keep: readonly string[] }>; lost: Readonly<{ directory: string; days: number }>; runs: Readonly<{ directory: string; days: number }> }>;
export type ReclaimRowV1 = Readonly<{ id: string; kind: "snapshots" | "cache" | "lost" | "runs" | "setup" | "overlay-volume" | "rust-contents"; state: "removed" | "thinned" | "would-remove" | "kept" | "failed" | "timed-out" | "absent"; bytes: number; freedBytes: number; key: string; params: Readonly<Record<string, string>> }>;
export type ReclaimRequestV1 = Readonly<{ policy: ReclaimPolicyV1; home: string; worktree: string; platform: string; floorBytes: number; targetBytes: number; nowMs: number; deadline: number; dryRun?: boolean; cancelled?: () => boolean }>;
export type ReclaimPortsV1 = EmergencyPortsV1 & {
  newest(path: string, deadline: number, youngerThan: number): Readonly<{ newestMs: number; partial: boolean; missing?: boolean }>;
  isLink(path: string): boolean;
  machine(worktree: string): Readonly<{ origin?: string }> | null;
  thin(args: readonly string[]): Readonly<{ status: number | null; error: string }>;
  dates(): readonly string[] | null;
  mountsOf(): readonly Readonly<{ device: string; path: string }>[] | null;
  allocated(path: string): number;
  lockPid(path: string): number;
  unlink(path: string): void;
};
export type ReclaimResultV1 = Readonly<{ active: boolean; rows: readonly ReclaimRowV1[]; bytes: number; files: number; note?: string }>;
/** 📸️ The arguments of the snapshot thinning call. */
export function reclaimThinArgsV1(policy: Pick<ReclaimSnapshotsPolicyV1, "mount" | "urgency" | "minimumBytes" | "maximumBytes">, freeBytes: number | null | undefined, targetBytes: number): string[] | null;
/** ⚖️️ Whether an entry goes, else why it stays. */
export function reclaimVerdictV1(input: Readonly<{ holders: readonly number[] | null; partial: boolean; newestMs: number; nowMs: number }>, ageMilliseconds: number): "take" | "holders-unknown" | "held" | "timed-out" | "young";
/** 🗓️ Whether a closed-list cache applies to a platform. */
export function reclaimCacheAppliesV1(cache: Readonly<{ platforms?: readonly string[] }>, platform: string): boolean;
/** 🔌️ The ports of this machine. */
export function reclaimPortsV1(base: EmergencyPortsV1, policy: Pick<ReclaimPolicyV1, "snapshots" | "overlayVolume">): ReclaimPortsV1;
/** 📸️ Thins the local snapshots. */
export function reclaimSnapshotsV1(request: ReclaimRequestV1, ports: ReclaimPortsV1, say?: (row: ReclaimRowV1) => void): ReclaimResultV1;
/** 🧰️ Empties the tool caches. */
export function reclaimCachesV1(request: ReclaimRequestV1, ports: ReclaimPortsV1, say?: (row: ReclaimRowV1) => void): ReclaimResultV1;
/** 🗄️ Removes old lost-and-found rounds and run records. */
export function reclaimLeftoversV1(request: ReclaimRequestV1, ports: ReclaimPortsV1, say?: (row: ReclaimRowV1) => void): ReclaimResultV1;
/** 🦀️ Whether an entry of a Rust compiler partition folder goes, else why it stays. */
export function reclaimRustVerdictV1(input: Readonly<{ link: boolean; mtimeMs: number; nowMs: number; leased: boolean | null; holders: readonly number[] | null; partial: boolean; newestMs: number }>, idleMilliseconds: number): "take" | "link" | "young" | "leases-unknown" | "leased" | "holders-unknown" | "held" | "timed-out";
/** 🦀️ Removes the idle, unheld, unleased entries of the mounted Rust compiler partition. */
export function reclaimRustContentsV1(request: ReclaimRequestV1, ports: ReclaimPortsV1, say?: (row: ReclaimRowV1) => void): ReclaimResultV1;
/** ⚖️️ The verdict on the retired overlay volume. */
export function reclaimOverlayVerdictV1(input: Readonly<{ present: boolean; mounted: boolean | null; identified: boolean; holders: readonly number[] | null; landLive: boolean }>): "absent" | "holders-unknown" | "foreign" | "land-active" | "held" | "take";
/** 👥️ The pids that hold a file or their working directory below one of the roots. */
export function reclaimOverlayHoldersV1(rows: readonly Readonly<{ pid: number; path: string }>[], roots: readonly string[], self?: readonly number[]): number[];
/** 💽️ Unmounts and removes the retired overlay volume and its backing images. */
export function reclaimOverlayVolumeV1(request: ReclaimRequestV1, ports: ReclaimPortsV1, say?: (row: ReclaimRowV1) => void): ReclaimResultV1;
