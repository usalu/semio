/** 🪞️ Declares the head divergence self-check for its TypeScript consumers; the script itself stays a plain `.mjs`. */
export type HeadsRowV1 = Readonly<{ path: string; hlc: string }>;
export type HeadsCutV1 = Readonly<Record<string, Readonly<{ segment: number; bytes: number }>>>;
export type HeadsSummaryV1 = Readonly<{ rows: number; root: string; buckets: string; floor: string; sample: readonly HeadsRowV1[] }>;
export type HeadsRecordV1 = HeadsSummaryV1 & Readonly<{ version: 1; originId: string; wallMs: number; cursors: HeadsCutV1 }>;
export type HeadsRelationV1 = "equal" | "ahead" | "behind" | "apart";
export type HeadsFindingRowV1 = Readonly<{ path: string; reference: string | null; other: string | null; bound: "reference" | "other" | null }>;
export type HeadsComparisonV1 = Readonly<{ relation: HeadsRelationV1; verdict: "same" | "unsettled" | "diverged"; buckets: readonly number[]; paths: readonly HeadsFindingRowV1[] }>;
export type HeadsFindingV1 = Readonly<{ worker: string; against: "authority" | "majority"; reference: string; verdict: "diverged"; buckets: readonly number[]; paths: readonly HeadsFindingRowV1[] }>;
export type HeadsHealInputV1 = Readonly<{ path: string; relation: HeadsRelationV1; referenceSha: string | null; otherSha: string | null; file: string | null; older: "ok" | "missing"; attested: "ok" | "missing"; attempts: number; lastMs: number | null; nowMs: number }>;
export type HeadsHealVerdictV1 = "republish" | "excluded" | "unsettled" | "no-head" | "unknown" | "same" | "moved" | "not-older" | "unattested" | "exhausted" | "cooling";
export type HeadsPolicyV1 = Readonly<{ version: 1; fileName: string; bucketCount: number; bucketHexWidth: number; sampleLimit: number; maximumPathBytes: number; intervalMilliseconds: number; freshMilliseconds: number; maximumBytes: number; maximumRecords: number; maximumPaths: number; authorityOrigins: readonly string[]; persistMilliseconds: number; repeatMilliseconds: number; maximumReports: number; healIntervalMilliseconds: number; maximumRequests: number; maximumHistoryPaths: number; cooldownMilliseconds: number; maximumAttempts: number; windowMilliseconds: number; stateFile: string; excludedPrefixes: readonly string[]; excludedNames: readonly string[] }>;
/** 📐️ The policy of the self-check. */
export const HEADS_POLICY_V1: HeadsPolicyV1;
/** 🗣️ The typed notices of the repair, both languages. */
export const HEADS_MESSAGES_V1: Readonly<Record<string, Readonly<{ en: string; de: string }>>>;
/** 🪣️ The bucket of a path. */
export function headsBucketV1(path: string): number;
/** 🔢️ The 32-bit FNV-1a hash of a text as eight hex characters. */
export function headsFnv32V1(text: string): string;
/** 🧮️ The term of one head. */
export function headsTermV1(path: string, hlc: string): number;
/** 🌳️ The root over the text of the buckets. */
export function headsRootV1(buckets: string): string;
/** 🧾️ The summary of the heads of a manifest. */
export function headsSummaryV1(rows: readonly HeadsRowV1[], limit?: number): HeadsSummaryV1;
/** ✂️ How one cut stands to another. */
export function headsRelationV1(left: HeadsCutV1, right: HeadsCutV1): HeadsRelationV1;
/** 🔬️ Compares a record with the reference at their cuts. */
export function headsCompareV1(reference: HeadsSummaryV1 & Readonly<{ cursors: HeadsCutV1 }>, other: HeadsSummaryV1 & Readonly<{ cursors: HeadsCutV1 }>, maximumPaths?: number): HeadsComparisonV1;
/** 🗳️ The record the members of a group are judged against. */
export function headsMajorityV1<T extends HeadsSummaryV1 & Readonly<{ originId: string }>>(group: readonly T[]): T | undefined;
/** 🧭️ The findings of a set of records. */
export function headsFindingsV1(records: readonly HeadsRecordV1[], nowMs: number, authorities?: readonly string[], maximumPaths?: number): readonly HeadsFindingV1[];
/** 🚫️ Whether a path is never repaired. */
export function headsExcludedV1(path: string): boolean;
/** ⚖️ The verdict of the coordinator on one finding. */
export function headsHealVerdictV1(input: HeadsHealInputV1): HeadsHealVerdictV1;
/** 🗣️ A typed notice in both languages. */
export function headsNoticeV1(key: string, params?: Readonly<Record<string, unknown>>): Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>;
/** 📍️ The record file of an origin below the store. */
export function headsFileV1(storeRoot: string, origin: string): string;
/** 🛡️ Whether a value is a closed record of its origin. */
export function headsRecordValidV1(value: unknown, origin: string): value is HeadsRecordV1;
/** 📚️ The valid records of every origin of the store. */
export function headsReadAllV1(storeRoot: string): readonly HeadsRecordV1[];
/** 🧾️ The contents the journals hold for heads `{path,hlc}`. */
export function headsResolveV1(storeRoot: string, heads: readonly HeadsRowV1[]): ReadonlyMap<string, Readonly<{ sha256: string; base: string | null; origin: string }>>;
