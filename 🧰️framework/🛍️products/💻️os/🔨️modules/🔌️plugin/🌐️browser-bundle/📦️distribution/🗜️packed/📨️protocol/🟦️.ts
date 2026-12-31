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

/** 🕹️ Checks the deferred-load command shape inside the generated worker. */
export function isPackedDeferredLoadCommand(value: unknown): value is PackedDeferredLoadCommand {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const command = value as Record<string, unknown>;
  if (Object.keys(command).length !== 4
    || !Object.hasOwn(command, "kind")
    || !Object.hasOwn(command, "operationId")
    || !Object.hasOwn(command, "attempt")
    || !Object.hasOwn(command, "action")) return false;
  const { kind, operationId, attempt, action } = command;
  return kind === "deferred-load-command"
    && typeof operationId === "string" && operationId.length > 0 && operationId.length <= 256 && [...operationId].length <= 128
    && typeof attempt === "number" && Number.isSafeInteger(attempt) && attempt >= 0
    && (action === "retry" || action === "cancel");
}
