/** 📖️ Bounded document-original read messages for one authenticated socket. */
import type { Frontier } from "./📥️upload.ts";
import { parseOriginalWireJson } from "./🔤️json.ts";

export type OriginalClient =
  | { OriginalOpen: { request_id: number; link_id: string; frontier: Frontier } }
  | { OriginalRead: { request_id: number; offset: number; length: number } }
  | { OriginalCancel: { request_id: number } };
export type OriginalServer =
  | { OriginalOpened: { request_id: number; length: number; hash: number[] } }
  | { OriginalPage: { request_id: number; offset: number; bytes: number[] } }
  | { OriginalClosed: { request_id: number } }
  | { OriginalMissing: { request_id: number; link_known: boolean } }
  | { OriginalProgress: { request_id: number; verified_bytes: number; total_bytes: number } }
  | { OriginalError: { request_id: number; code: "InvalidRequest" | "StaleFrontier" | "Unavailable" | "Corrupt" | "Canceled" } };

const object = (value: unknown, keys: string[]): value is Record<string, any> => typeof value === "object" && value !== null && !Array.isArray(value) && Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
const natural = (value: unknown): value is number => typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
const octets = (value: unknown, min: number, max: number): value is number[] => Array.isArray(value) && value.length >= min && value.length <= max && value.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255);
const frontier = (value: unknown): value is Frontier => object(value, ["document_id", "head_edit_ordinal", "head_edit_id", "last_commit_seq", "chain_hash"]) && typeof value.document_id === "string" && typeof value.head_edit_id === "string" && natural(value.head_edit_ordinal) && natural(value.last_commit_seq) && octets(value.chain_hash, 32, 32);
function parse(text: string): [string, any] | undefined {
  const value = parseOriginalWireJson(text);
  if (typeof value !== "object" || value === null || Array.isArray(value) || Object.keys(value).length !== 1) return;
  return Object.entries(value)[0];
}

/** 📥️ Decodes a bounded original-read client message. */
export function decodeOriginalClient(text: string): OriginalClient | undefined {
  const entry = parse(text);
  if (!entry) return;
  const [kind, value] = entry;
  if (kind === "OriginalOpen" && object(value, ["request_id", "link_id", "frontier"]) && natural(value.request_id) && typeof value.link_id === "string" && new TextEncoder().encode(value.link_id).length > 0 && new TextEncoder().encode(value.link_id).length <= 256 && frontier(value.frontier)) return { OriginalOpen: { request_id: value.request_id, link_id: value.link_id, frontier: value.frontier } };
  if (kind === "OriginalRead" && object(value, ["request_id", "offset", "length"]) && natural(value.request_id) && natural(value.offset) && natural(value.length) && value.length > 0 && value.length <= 16384) return { OriginalRead: { request_id: value.request_id, offset: value.offset, length: value.length } };
  if (kind === "OriginalCancel" && object(value, ["request_id"]) && natural(value.request_id)) return { OriginalCancel: { request_id: value.request_id } };
}

/** 📥️ Decodes a bounded original-read server message. */
export function decodeOriginalServer(text: string): OriginalServer | undefined {
  const entry = parse(text);
  if (!entry) return;
  const [kind, value] = entry;
  if (kind === "OriginalOpened" && object(value, ["request_id", "length", "hash"]) && natural(value.request_id) && natural(value.length) && octets(value.hash, 32, 32)) return { OriginalOpened: { request_id: value.request_id, length: value.length, hash: value.hash } };
  if (kind === "OriginalPage" && object(value, ["request_id", "offset", "bytes"]) && natural(value.request_id) && natural(value.offset) && octets(value.bytes, 1, 16384)) return { OriginalPage: { request_id: value.request_id, offset: value.offset, bytes: value.bytes } };
  if (kind === "OriginalClosed" && object(value, ["request_id"]) && natural(value.request_id)) return { OriginalClosed: { request_id: value.request_id } };
  if (kind === "OriginalMissing" && object(value, ["request_id", "link_known"]) && natural(value.request_id) && typeof value.link_known === "boolean") return { OriginalMissing: { request_id: value.request_id, link_known: value.link_known } };
  if (kind === "OriginalProgress" && object(value, ["request_id", "verified_bytes", "total_bytes"]) && natural(value.request_id) && natural(value.verified_bytes) && natural(value.total_bytes) && value.verified_bytes <= value.total_bytes) return { OriginalProgress: { request_id: value.request_id, verified_bytes: value.verified_bytes, total_bytes: value.total_bytes } };
  if (kind === "OriginalError" && object(value, ["request_id", "code"]) && natural(value.request_id) && ["InvalidRequest", "StaleFrontier", "Unavailable", "Corrupt", "Canceled"].includes(value.code)) return { OriginalError: { request_id: value.request_id, code: value.code } };
}

/** 📤️ Encodes a valid original-read client message. */
export function encodeOriginalClient(value: OriginalClient): string | undefined { const text = JSON.stringify(value); return decodeOriginalClient(text) ? text : undefined; }
/** 📤️ Encodes a valid original-read server message. */
export function encodeOriginalServer(value: OriginalServer): string | undefined { const text = JSON.stringify(value); return decodeOriginalServer(text) ? text : undefined; }
