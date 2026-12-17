/** 🔢️ A byte count, `null` when the machine does not report it. */
export type FleetBytesV1 = number | null;
/** ⚙️ The CPU of one machine: busy share 0..1, load average, logical cores. */
export type FleetCpuV1 = Readonly<{busy: number | null; load: number | null; cores: number | null}>;
/** 🧠️ The memory of one machine; `usedBytes` is total minus available. */
export type FleetMemoryV1 = Readonly<{totalBytes: FleetBytesV1; availableBytes: FleetBytesV1; usedBytes: FleetBytesV1; compressedBytes: FleetBytesV1; swapUsedBytes: FleetBytesV1; pressure: string | number | null}>;
/** 💽️ The disk of one machine. */
export type FleetDiskV1 = Readonly<{freeBytes: FleetBytesV1; totalBytes: FleetBytesV1}>;
/** 🖥️ One machine entry of `🧬️resources.json`. */
export type FleetMachineResourcesV1 = Readonly<{atMs: number | null; fresh: boolean; cpu: FleetCpuV1; memory: FleetMemoryV1; disk: FleetDiskV1}>;
/** 📊️ The observation of `🧬️resources.json`. */
export type FleetResourcesV1 = Readonly<{version: 1; observedAtMs: number; partial: boolean; machines: Readonly<Record<string, FleetMachineResourcesV1>>}>;
/** 📦️ The value of one series in one ring slot. */
export type RingSampleV1 = Readonly<{count: number; min: number; max: number; sum: number; last: number}>;
/** 📦️ The newest sample of a series with the start of its slot. */
export type RingNewestV1 = RingSampleV1 & Readonly<{atMs: number}>;
/** 🧾️ The decoded header of a metric ring. */
export type RingHeaderV1 = Readonly<{version: number; tier: number; stepMs: number; slots: number; series: number; namesBytes: number; slotBytes: number; dataOffset: number; newestMs: number; createdMs: number}>;
/** ⏱️ The rules of the reader. */
export type FleetResourcesPolicyV1 = Readonly<{staleMs: number; deadlineMs: number; concurrency: number; tiers: readonly Readonly<{file: string; slots: number}>[]}>;
/** 🗒️ The memory record of an origin in bytes. */
export type FleetMemoryRecordV1 = Readonly<{atMs: number; total: number; available: number; compressed: number | null; swap: number | null; pressure: string | number | null}>;

/** ⏱️ The rules of the reader. */
export const fleetResourcesPolicyV1: FleetResourcesPolicyV1;
/** 🧾️ Decodes the header of a metric ring, `null` when it is none. */
export function decodeRingHeaderV1(buffer: Uint8Array): RingHeaderV1 | null;
/** 🔬️ Decodes one ring slot. */
export function decodeRingSlotV1(buffer: Uint8Array, header: RingHeaderV1, names: readonly string[], wanted: readonly string[]): {atMs: number | null; values: Map<string, RingSampleV1>};
/** 📈️ The newest sample of every wanted series of one ring file. */
export function readRingTailV1(file: string, wanted?: readonly string[], slots?: number): Promise<Map<string, RingNewestV1>>;
/** 🧠️ Projects the memory record of an origin, `undefined` when corrupt. */
export function projectMemoryRecordV1(record: unknown): FleetMemoryRecordV1 | undefined;
/** 🧮️ Merges the memory record and the ring samples of one origin. */
export function projectMachineV1(memory: FleetMemoryRecordV1 | undefined, ring: ReadonlyMap<string, RingNewestV1>, nowMs: number, staleMs?: number): FleetMachineResourcesV1;
/** 📊️ The CPU and memory usage of every fleet machine; never throws. */
export function readFleetResourcesV1(options: {storeRoot: string; nowMs?: number; staleMs?: number; deadlineMs?: number; concurrency?: number; signal?: AbortSignal; policy?: FleetResourcesPolicyV1}): Promise<FleetResourcesV1>;
/** 🌡️ Samples this machine live as one machine entry. */
export function sampleLocalResourcesV1(options?: {intervalMs?: number; signal?: AbortSignal}): Promise<FleetMachineResourcesV1>;
