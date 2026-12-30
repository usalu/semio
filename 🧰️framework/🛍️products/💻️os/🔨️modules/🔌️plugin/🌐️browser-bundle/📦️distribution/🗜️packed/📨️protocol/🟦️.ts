import { compileJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { PackedLoadCode, PackedLoadEvent, PackedLoadStage } from "../📥️loader/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

export type PackedDeferredLoadEvent = Omit<PackedLoadEvent, "kind" | "stage" | "code"> & Readonly<{
  kind: "deferred-load";
  operationId: string;
  attempt: number;
  revision: number;
}> & (
  Readonly<{ stage: "paused" | "failed"; code: Exclude<PackedLoadCode, "cancelled"> }>
  | Readonly<{ stage: Exclude<PackedLoadStage, "failed">; code?: never }>
);

export type PackedDeferredLoadCommand = Readonly<{
  kind: "deferred-load-command";
  operationId: string;
  attempt: number;
  action: "retry" | "cancel";
}>;

const eventValidator = compileJsonSchemaSubset(schema.$defs.PackedDeferredLoadEvent, schema);

/** 📨️ Admits deferred-load notices only when their syntax matches the packed worker protocol. */
export function isPackedDeferredLoadEvent(value: unknown): value is PackedDeferredLoadEvent {
  return eventValidator.validate(value).length === 0;
}

/** 📨️ Admits a scoped command; self-contained because the shard embeds its source. */
export function isPackedDeferredLoadCommand(value: unknown): value is PackedDeferredLoadCommand {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return Object.keys(row).sort().join(",") === "action,attempt,kind,operationId" && row.kind === "deferred-load-command" && typeof row.operationId === "string" && [...row.operationId].length >= 1 && [...row.operationId].length <= 128 && Number.isSafeInteger(row.attempt) && (row.attempt as number) >= 0 && (row.action === "retry" || row.action === "cancel");
}
