/** 📐️ A decoded text selection page. Ownership must be checked by the live receiver. */
export type WindowSelectionReceiptV1 = Readonly<{
  version: 1; kind: "window-transient-text-selection";
  activationGeneration: string; actionSequence: string; operationId: string; operationGeneration: string; instanceId: number;
  documentGeneration: string; windowId: string; windowKindId: string; generationBefore: string; generationAfter: string;
  selection: Readonly<{ start: string; end: string; splice: string }> | null;
}>;
const MAX_U64 = (1n << 64n) - 1n;
const KEYS = ["version","kind","activationGeneration","actionSequence","operationId","operationGeneration","instanceId","documentGeneration","windowId","windowKindId","generationBefore","generationAfter","selection"];
function record(value: unknown, keys: readonly string[]): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("window-selection.invalid-record");
  const row = value as Record<string, unknown>;
  if (Object.keys(row).length !== keys.length || keys.some((key) => !Object.hasOwn(row,key))) throw new Error("window-selection.invalid-fields");
  return row;
}
function u64(value: unknown): string {
  if (typeof value !== "string" || !/^(?:0|[1-9][0-9]{0,19})$/u.test(value) || BigInt(value) > MAX_U64) throw new Error("window-selection.invalid-u64");
  return value;
}
function address(value: unknown): string {
  if (typeof value !== "string" || value.length === 0 || new TextEncoder().encode(value).byteLength > 1024) throw new Error("window-selection.invalid-address");
  return value;
}
/** 🧾️ Parses the closed shape and generation transition; it does not authenticate a page. */
export function parseWindowSelectionReceiptV1(value: unknown): WindowSelectionReceiptV1 {
  const row = record(value, KEYS);
  if (row.version !== 1 || row.kind !== "window-transient-text-selection" || !Number.isInteger(row.instanceId) || (row.instanceId as number) < 0 || (row.instanceId as number) > 0xffffffff) throw new Error("window-selection.invalid-header");
  const activationGeneration=u64(row.activationGeneration),actionSequence=u64(row.actionSequence),operationId=u64(row.operationId),operationGeneration=u64(row.operationGeneration),documentGeneration=u64(row.documentGeneration),generationBefore=u64(row.generationBefore),generationAfter=u64(row.generationAfter);
  if (activationGeneration === "0" || actionSequence === "0" || BigInt(generationBefore) + 1n !== BigInt(generationAfter)) throw new Error("window-selection.invalid-transition");
  let selection: WindowSelectionReceiptV1["selection"] = null;
  if (row.selection !== null) { const selected=record(row.selection,["start","end","splice"]); selection={start:u64(selected.start),end:u64(selected.end),splice:u64(selected.splice)}; }
  return {version:1,kind:"window-transient-text-selection",activationGeneration,actionSequence,operationId,operationGeneration,instanceId:row.instanceId as number,documentGeneration,windowId:address(row.windowId),windowKindId:address(row.windowKindId),generationBefore,generationAfter,selection};
}
