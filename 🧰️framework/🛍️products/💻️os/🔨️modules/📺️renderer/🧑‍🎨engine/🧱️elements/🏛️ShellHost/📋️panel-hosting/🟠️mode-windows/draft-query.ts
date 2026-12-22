import type { RetainedBrowserActorUiV1 } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
/** 🧮️ Routes formula previews through the owning mounted spreadsheet actor. */
import type { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import type { UiControlPort } from "../../../🗣️Interpreter/🎛️control-port/🟦️.ts";
import type { LocalDocumentOwnerV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { type DocumentDraftAnswer, type DocumentDraftQuery, queryDocumentDraft } from "../../../🗣️Interpreter/🔍️draft-preview/contract.ts";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";

const CAPABILITY = "xlsx.formula-preview.v1";
const answerFields = new Set(["owner", "window", "revision", "sequence", "status", "value"]);

function decodeAnswer(bytes: Uint8Array): DocumentDraftAnswer | undefined {
  const decoded: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  if (typeof decoded !== "object" || decoded === null || Array.isArray(decoded) || Object.keys(decoded).some((key) => !answerFields.has(key))) return;
  const { owner, window, revision, sequence, status, value } = decoded as Record<string, unknown>;
  if (typeof owner !== "string" || typeof window !== "string" || typeof revision !== "string" || typeof sequence !== "number" || !Number.isSafeInteger(sequence)) return;
  if (status === "value") return typeof value === "string" ? { owner, window, revision, sequence, status, value } : undefined;
  if ((status === "unresolved" || status === "unsupported" || status === "cancelled") && value === undefined) return { owner, window, revision, sequence, status };
}

function xlsxDraftQuery(
  store: UiDocumentStore,
  window: string,
  owner: LocalDocumentOwnerV1,
  query: (capability: string, payload: Uint8Array, signal: AbortSignal) => Promise<Uint8Array | undefined>,
  controller: string,
): UiControlPort["queryDraft"] {
  if (!controller.startsWith("s.stdio.xlsx@")) return;
  let sequence = 0;
  return async (record, formula, signal) => {
    const component = record.component;
    if (component.type !== "input" || (component.completion !== "xlsx-formula-en" && component.completion !== "xlsx-formula-de")) return;
    const revision = component.publicationRevision;
    if (revision == null || formula.length > 8192 || !formula.startsWith("=")) return;
    const binding = record.bindings?.find((candidate) => candidate.trigger === "commit" && candidate.action.scope === controller && candidate.action.name === "set-cell" && candidate.action.version === 1);
    const args = binding?.args;
    if (args === null || typeof args !== "object" || Array.isArray(args)) return;
    const { sheetName, row, column } = args;
    if (typeof sheetName !== "string" || typeof row !== "number" || typeof column !== "number"
      || !Number.isSafeInteger(row) || row < 1 || row > 1048576 || !Number.isSafeInteger(column) || column < 0 || column >= 16384) return;
    const request: DocumentDraftQuery = { owner: owner.id, window, revision, sequence: ++sequence, sheet: sheetName, row, column, formula };
    const current = () => ({ identity: request, active: owner.active && store.getNodeSnapshot(record.id) === record });
    try {
      const result = await queryDocumentDraft(request, signal, current, async (body, abort) => {
        const response = await query(CAPABILITY, new TextEncoder().encode(JSON.stringify(body)), abort);
        return response === undefined ? undefined : decodeAnswer(response);
      });
      return result?.status === "value" ? result.value : undefined;
    } catch {
      return undefined;
    }
  };
}


export function mountedXlsxDraftQuery(store: UiDocumentStore, window: string, owner: LocalDocumentOwnerV1 | null | undefined, plugin: PluginWasmHandle | undefined, instanceId: number, controller: string): UiControlPort["queryDraft"] {
  if (!plugin?.queryInstance || !owner || owner.identity.sessionInstanceId !== instanceId || owner.identity.pluginId !== plugin.pluginId) return;
  return xlsxDraftQuery(store, window, owner, (capability, payload, signal) => plugin.queryInstance!(instanceId, capability, payload, signal), controller);
}

export function browserXlsxDraftQuery(store: UiDocumentStore, window: string, owner: LocalDocumentOwnerV1 | null | undefined, actor: RetainedBrowserActorUiV1 | undefined, controller: string): UiControlPort["queryDraft"] {
  if (!owner || !actor || actor.identity === null || !owner.active || owner.identity.sessionInstanceId !== actor.sessionInstanceId || owner.identity.clientInstanceId !== actor.clientInstanceId) return;
  return xlsxDraftQuery(store, window, owner, async (capability, payload, signal) => {
    const result = await actor.queries.query({ spaceId: actor.scope.spaceId, documentId: actor.scope.documentId, clientInstanceId: actor.clientInstanceId, verifiedSurfaceId: actor.verifiedSurfaceId, activationGeneration: actor.activationGeneration, surfaceKey: window, surfaceRevision: store.getRevisionSnapshot() }, capability, new TextDecoder("utf-8", { fatal: true }).decode(payload), signal);
    return result?.outcome === "answered" && result.answer !== undefined ? new TextEncoder().encode(result.answer) : undefined;
  }, controller);
}
