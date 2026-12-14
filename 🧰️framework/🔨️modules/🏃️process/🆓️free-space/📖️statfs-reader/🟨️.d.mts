import type {BigIntStatsFs,StatsFs} from "node:fs";

/** 📍️ The file this reader was loaded from. */
export const statfsReaderFileV1: string;
/** 💽️ The host `statfs` row of a path. */
export function readStatfsSyncV1(path: string, options?: { bigint?: false }): StatsFs;
export function readStatfsSyncV1(path: string, options: { bigint: true }): BigIntStatsFs;
/** 🧮️ The counters of a statfs row that the derivations read. */
export type StatfsCountersV1 = Readonly<{ bsize: number | bigint; blocks: number | bigint; bfree: number | bigint; bavail: number | bigint }>;
/** 🆓️ The bytes available on a volume: `bavail` times `bsize`. */
export function statfsFreeBytesOfRowV1(row: Pick<StatfsCountersV1, "bsize" | "bavail">): number;
/** 📊️ The size of a volume and the bytes in use on it. */
export function statfsVolumeBytesOfRowV1(row: StatfsCountersV1): { readonly volumeBytes: number; readonly usedBytes: number };
/** 🆓️ The bytes available to an unprivileged process on the volume of a path. */
export function statfsFreeBytesSyncV1(path: string): number;
/** 📊️ The size of the volume of a path and the bytes in use on it. */
export function statfsVolumeBytesSyncV1(path: string): { readonly volumeBytes: number; readonly usedBytes: number };
