import type { CoreReceipt } from "./browser-fingerprint.ts";
export function editorCoreNames(product: Readonly<Record<string, string>>): string[];
export function verifiedCoreReceipts(expected: Readonly<Record<string, string>>, expectedCores: readonly string[], served: Record<string, CoreReceipt[]>): boolean;
