import type {PluginCatalogRowsV1,PluginCatalogRowV1} from "@semio-tech/framework/plugin-catalog";
import contract from "../🛂️descriptor-verification/🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { jsonDocumentDuplicateKeys } from "../../../../../🦑️repo/🔨️modules/📚️library/🧬️schema/🔣️json-document/🟦️.ts";

export const REGISTRY_DESCRIPTOR_MAX_BYTES = 4 * 1024 * 1024;

/** 📡️ The guest↔host app channel the host speaks, owned by the descriptor contract's `executionProtocol` const. */
export const REGISTRY_HOST_APP_CHANNEL_VERSION: number = contract.$defs.PackageDescriptorV1.properties.executionProtocol.properties.appChannelVersion.const;

/** 🕰️ A descriptor compiled against another app channel: release gates refuse it, dev generation withholds its plugin. */
export class StaleChannelDescriptorError extends Error {
  readonly descriptorChannel: unknown;
  readonly hostChannel: number;
  constructor(descriptorChannel: unknown, hostChannel: number = REGISTRY_HOST_APP_CHANNEL_VERSION) {
    super(`Stale registry descriptor: app channel ${JSON.stringify(descriptorChannel)} differs from the host app channel ${hostChannel}`);
    this.descriptorChannel = descriptorChannel;
    this.hostChannel = hostChannel;
    this.name = "StaleChannelDescriptorError";
  }
}

/** 🚫️ A descriptor that violates the current descriptor contract: release gates refuse it, dev generation withholds its plugin and reports `detail`. */
export class InvalidDescriptorError extends Error {
  readonly detail: string;
  constructor(detail: string, source?: string) {
    super(`Invalid registry descriptor${source === undefined ? "" : ` ${source}`}: ${detail}`);
    this.detail = detail;
    this.name = "InvalidDescriptorError";
  }
}

/** 🧾️ Decodes the current catalog descriptor protocol without losing byte or member identity; `source` names the offending descriptor in every refusal. */
export function decodeRegistryDescriptorV1(bytes: Uint8Array, source?: string): Record<string, unknown> {
  const at = source === undefined ? "" : ` ${source}`;
  if (bytes.byteLength === 0 || bytes.byteLength > REGISTRY_DESCRIPTOR_MAX_BYTES) throw new Error("Registry descriptor exceeds its byte boundary");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes), value: unknown = JSON.parse(text);
  if (jsonDocumentDuplicateKeys(text).length) throw new Error("Registry descriptor repeats an object member");
  const protocol = value !== null && typeof value === "object" && !Array.isArray(value) ? (value as { executionProtocol?: unknown }).executionProtocol : undefined;
  const channel = protocol !== null && typeof protocol === "object" && !Array.isArray(protocol) ? (protocol as { appChannelVersion?: unknown }).appChannelVersion : undefined;
  if (channel !== undefined && channel !== REGISTRY_HOST_APP_CHANNEL_VERSION) throw new StaleChannelDescriptorError(channel);
  const errors = validateJsonSchemaSubset(contract.$defs.PackageDescriptorV1, value, contract);
  if (errors.length) throw new InvalidDescriptorError(errors.slice(0, 8).join("; "), source);
  return value as Record<string, unknown>;
}

export type InjectedPluginCatalogV1=PluginCatalogRowsV1;
export type PluginCatalogIdV1=PluginCatalogRowV1["pluginId"];
export type PluginCatalogTextV1=PluginCatalogRowV1["wasmOut"];
export type PluginCatalogTextsV1=PluginCatalogRowV1["consumes"];
export type PluginCatalogTargetV1=PluginCatalogRowV1;
export type PluginCatalogHostV1=PluginCatalogRowsV1["hosts"][number];
export type PluginCatalogPlaygroundV1=PluginCatalogRowsV1["playgrounds"][number];
