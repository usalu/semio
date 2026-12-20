export type CensusVolumeV1 = Readonly<{ containerBytes: number; containerFreeBytes: number; dataBytes: number; siblingBytes: number }>;
export type CensusLabelV1 = Readonly<{ en: string; de: string }>;
export type CensusPolicyV1 = Readonly<{ budgetMilliseconds: number; continuedBudgetMilliseconds?: number; unitMilliseconds?: number; maximumImages?: number; imageNames?: readonly string[]; volume?: Readonly<{ mount: string; milliseconds: number }>; sliceMilliseconds: number; firstSliceMilliseconds: number; refreshMilliseconds: number; graceMilliseconds: number; snapshotMilliseconds: number; maximumRows: number; maximumPending: number; stateFile: string; groups: Readonly<Record<string, CensusLabelV1>>; labels: Readonly<Record<string, CensusLabelV1>>; roots: readonly Readonly<{ group: string; base: "home" | "temporary" | "root"; path: readonly string[]; children?: boolean; skip?: readonly string[] }>[]; snapshots: Readonly<{ command: string; mount: string }> }>;
export type CensusUnitV1 = { group: string; path: string; rel: string; bytes: number; files: number; unreadable: number; walkedMs: number; images: { path: string; bytes: number }[]; done: boolean; stack: string[] | null; device: number | null; blocked?: string; bounded?: number };
export type CensusStateV1 = { version: 1; startedMs: number; updatedMs: number; units: Record<string, CensusUnitV1>; current?: string };
export type CensusPortsV1 = {
  now(): number;
  lstat(path: string): Readonly<{ dev: number; blocks: number; isDirectory: boolean; isLink: boolean }> | null;
  list(path: string): readonly Readonly<{ name: string; isDirectory: boolean }>[] | null;
  volume?(): CensusVolumeV1 | null;
  cancelled?(): boolean;
  snapshots(): Readonly<{ state: "ok" | "failed" | "unavailable"; dates: readonly string[] }>;
  bases: Readonly<Record<string, string | null>>;
  walk?(directory: string, policy: CensusPolicyV1, bases: Readonly<Record<string, string | null>>, file: string): Readonly<{ killed: boolean }>;
  read(file: string): unknown;
  write(file: string, value: unknown): void;
  save?(state: CensusStateV1): void;
};
export type CensusRowV1 = Readonly<{ id: string; group: string; path: string; rel: string; bytes: number; files: number; state: "done" | "partial" | "unreadable" | "blocked" | "bounded"; unreadable: number; blocked?: string; open?: number; label: CensusLabelV1 }>;
export type CensusReportV1 = Readonly<{ complete: boolean; partial: boolean; pending: number; count: number; startedMs: number; updatedMs: number; usedBytes: number | null; accountedBytes: number; unaccountedBytes: number | null; volume?: Readonly<CensusVolumeV1 & { unwalkedBytes: number }>; progress: Readonly<{ finished: number; total: number; files: number; open: number; walkedMs: number }>; images: readonly Readonly<{ path: string; bytes: number; unit: string }>[]; imageBytes: number; groups: readonly Readonly<{ group: string; bytes: number; en: string; de: string }>[]; rows: readonly CensusRowV1[]; snapshots?: Readonly<{ state: "ok" | "failed" | "unavailable"; dates: readonly string[] }> }>;
/** 🏷️ The bilingual label of a folder. */
export function censusLabelV1(policy: Pick<CensusPolicyV1, "labels" | "groups">, group: string, rel: string): CensusLabelV1;
/** 🧭️ The folders to size. */
export function censusUnitsV1(policy: Pick<CensusPolicyV1, "roots">, bases: Readonly<Record<string, string | null>>, names: (path: string) => readonly string[] | null): { id: string; group: string; path: string; rel: string }[];
/** 🔄️ Merges the folders into the kept state. */
export function censusMergeV1(policy: Pick<CensusPolicyV1, "refreshMilliseconds">, state: unknown, units: readonly { id: string; group: string; path: string; rel: string }[], nowMs: number): CensusStateV1;
/** 🚶️ Advances one folder until the deadline. */
export function censusWalkV1(policy: Pick<CensusPolicyV1, "maximumPending" | "imageNames" | "maximumImages">, unit: CensusUnitV1, deadline: number, ports: Pick<CensusPortsV1, "now" | "lstat" | "list" | "cancelled">): CensusUnitV1;
/** ⛔️ Closes a folder that walked its time as bounded. */
export function censusBoundV1(policy: Pick<CensusPolicyV1, "unitMilliseconds">, unit: CensusUnitV1): CensusUnitV1;
/** 🧮️ The split of an APFS container. */
export function censusVolumeV1(info: unknown): CensusVolumeV1 | null;
/** ⏱️ Spends the budget in round robin. */
export function censusStepV1(policy: Pick<CensusPolicyV1, "budgetMilliseconds" | "sliceMilliseconds" | "maximumPending" | "unitMilliseconds" | "imageNames">, state: CensusStateV1, ports: Pick<CensusPortsV1, "now" | "lstat" | "list" | "save" | "cancelled">): CensusStateV1;
/** 📋️ The rows and totals of the report. */
export function censusReportV1(policy: Pick<CensusPolicyV1, "labels" | "groups" | "maximumRows">, state: CensusStateV1, usedBytes: number | null | undefined, volume?: CensusVolumeV1 | null): CensusReportV1;
/** 📸️ The dates of a snapshot listing. */
export function censusSnapshotDatesV1(text: string): string[];
/** 🧱️ The base folders of an environment. */
export function censusBasesV1(environment: Record<string, string | undefined>): Record<string, string | null>;
/** 🔌️ The real ports of this machine. */
export function censusPortsV1(policy: Pick<CensusPolicyV1, "snapshots" | "snapshotMilliseconds">, environment?: Record<string, string | undefined>): CensusPortsV1;
/** 🔭️ Runs one incremental pass. */
export function censusRunV1(directory: string, policy: CensusPolicyV1, ports: CensusPortsV1, usedBytes: number | null | undefined, walk?: boolean): CensusReportV1 | undefined;
/** 🧒️ The walk of one call, run in a child process. */
export function censusChildV1(input: Readonly<{ policy: CensusPolicyV1; bases: Readonly<Record<string, string | null>>; file: string; directory: string }>): void;
/** 🪤️ Marks the folder in progress of a killed child as blocked. */
export function censusBlockedV1(state: CensusStateV1, where?: string): CensusStateV1;
