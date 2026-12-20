import type {AccountToolIdV1, detectToolV1} from "../🟨️accounts.mjs";

/** 🌐️ One pinned per-user download. */
export type AssistantDownloadV1 = Readonly<{url: string; sha256: string; bytes: number; install: Readonly<Record<string, unknown> & {kind: "app" | "binary" | "package" | "installer" | "squirrel" | "appimage"}>}>;
/** ✋️ A host that can only install by hand. */
export type AssistantManualV1 = Readonly<{manual: Readonly<{en: string; de: string}>}>;
/** 🎛️ The replaceable parts of verify and prepare. */
export type AssistantOptionsV1 = Readonly<{detect?: typeof detectToolV1; host?: string; say?: (line: string) => void; distribution?: AssistantDownloadV1 | AssistantManualV1 | undefined}>;
/** 📌️ The pins. */
export const assistantPinsV1: Readonly<{version: 1; tools: Readonly<Record<AccountToolIdV1, Readonly<{version: string; hosts: Readonly<Record<string, AssistantDownloadV1 | AssistantManualV1>>}>>>}>;
/** 🖥️ The pin host of a machine. */
export function assistantHostV1(platform?: string, arch?: string): string;
/** 📦️ What a host gets for one tool. */
export function assistantDistributionV1(id: AccountToolIdV1, host?: string): AssistantDownloadV1 | AssistantManualV1 | undefined;
/** 💬️ One bilingual line of the installer. */
export function assistantNoticeV1(key: string, values?: Readonly<Record<string, string | number>>): string;
/** ⬇️ Streams a pinned download into a file and checks size and sha256. */
export function downloadPinnedV1(pin: Readonly<{url: string; sha256: string; bytes: number}>, file: string, options?: Readonly<{signal?: AbortSignal; progress?: (percent: number) => void; fetcher?: typeof fetch}>): Promise<string>;
/** 🔎️ 0 when nothing is to install, 1 when the tool is missing. */
export function verifyAssistantV1(id: AccountToolIdV1, options?: AssistantOptionsV1): Promise<0 | 1>;
/** 📥️ Installs one missing tool from its pin, `null` when nothing was to do. */
export function prepareAssistantV1(id: AccountToolIdV1, options?: AssistantOptionsV1 & Readonly<{signal?: AbortSignal; environment?: Readonly<Record<string, string | undefined>>; fetcher?: typeof fetch; version?: string}>): Promise<string | null>;
