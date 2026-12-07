/** 🧬️ Language-neutral model: `🧬️schema/🔣️.json`; identifiers are validated and authorized by the host. */
export const BLOB_CUSTODY_PAGE_BYTES = 8192;
export type BlobCustodyRequest =
  | Readonly<{ kind: "open"; document: string; revision: string; link: string; address: string }>
  | Readonly<{ kind: "verify"; lease: string; limit: number }>
  | Readonly<{ kind: "read"; lease: string; offset: number; limit: number }>
  | Readonly<{ kind: "close" | "cancel" | "commit"; lease: string }>
  | Readonly<{ kind: "begin-write"; capture: string }>
  | Readonly<{ kind: "write"; lease: string; offset: number; limit: number }>;
export type BlobCustodyResponse =
  | Readonly<{ kind: "opened"; lease: string }>
  | Readonly<{ kind: "pending"; scanned: number; total: number }>
  | Readonly<{ kind: "ready" | "stored"; address: string; length: number }>
  | Readonly<{ kind: "page"; offset: number; bytes: readonly number[]; end: boolean }>
  | Readonly<{ kind: "accepted"; offset: number }>
  | Readonly<{ kind: "closed" | "missing" | "cancelled" }>
  | Readonly<{ kind: "fault"; code: "stale-source" | "stale-lease" | "invalid-range" | "hash-mismatch" | "permission" | "io" | "capacity" | "deadline" }>;
