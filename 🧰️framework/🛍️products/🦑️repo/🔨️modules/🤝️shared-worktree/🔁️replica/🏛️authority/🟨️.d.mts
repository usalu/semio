/** 🏛️ Declares the authority republish module for its TypeScript consumers (the daemon and the tests); the module itself stays a plain `.mjs` so the healer sidecar runs it without a type step. */
import type schemaDocument from "./🧬️schema/🔣️.json";

/** 🏛️ The authority republish policy.
 * @see ./🧬️schema/🔣️.json */
export const AUTHORITY_POLICY_V1: typeof schemaDocument.definitions.Policy.const;

/** 🏛️ One request of a batch file: the authority keeps `sha256` at `path` and answers the stale content `base` of the event `hlc` of `origin` with a put of its own content on that base. */
export type AuthorityRequestV1 = Readonly<{ version: 1; path: string; sha256: string; base: string; hlc: string; origin: string; atMs: number }>;

/** 🏛️ What the daemon sees of a request: the file now (`sha256`, `null` when absent, `other` when no regular file) and the register head put of the path (`null` when it is no put). */
export type AuthorityCaseV1 = Readonly<{ path: string; sha256: string; base: string; file: string | null; head: string | null }>;

/** 🏛️ What happens to a request. */
export type AuthorityVerdictV1 = "republish" | "excluded" | "same-base" | "gone" | "not-file" | "moved" | "unregistered";

/** 🚫️ Whether a path is never answered. */
export function authorityExcludedV1(path: string): boolean;
/** ⚖️ The verdict on one request. */
export function authorityVerdictV1(input: AuthorityCaseV1): AuthorityVerdictV1;
/** 📮️ The drop directory of the requests of a worktree. */
export function authorityDirectoryV1(worktree: string): string;
/** 🖋️ Writes the requests as one batch file and returns its name (nothing for an empty list). */
export function writeAuthorityBatchV1(worktree: string, requests: readonly AuthorityRequestV1[]): string | undefined;
/** 📊️ How many requests wait in the drop directory. */
export function pendingAuthorityRequestsV1(worktree: string): number;
/** 🪣️ Takes at most `limit` requests from the oldest batch files, at most one turn per interval. */
export function takeAuthorityRequestsV1(worktree: string, nowMs: number, limit?: number): readonly AuthorityRequestV1[];
