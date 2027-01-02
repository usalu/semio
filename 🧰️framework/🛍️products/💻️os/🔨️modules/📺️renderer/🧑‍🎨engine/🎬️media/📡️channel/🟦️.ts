import { decodePackValue } from "@semio-tech/framework/packs";
import { isFaultNoticeCode, SemioFaultError } from "@semio-tech/framework";
import { decodeFaultFromWire, parseMediaExportPort, qualifyMediaExportPort, type AppChannelClient } from "@semio-tech/framework/app-channel";
import type { AppFrameValue, MediaExportHandle } from "@semio-tech/framework/wire-contracts";
import { assertMediaExportAuthority, MediaExportTerminalFault, type MediaTransportPort } from "../🚚️lifecycle/🟦️.ts";

function reply<T>(frames: readonly AppFrameValue[], select: (frame: AppFrameValue) => T | undefined, terminalPoll = false): T {
  const failures = frames.filter((frame) => "Error" in frame);
  const replies = frames.map(select).filter((value): value is T => value !== undefined);
  if (failures.length > 0) {
    if (failures.length !== 1 || replies.length > 0) throw new Error("media-export.ambiguous-reply");
    const { in_reply_to: sequence, fault: bytes } = failures[0]!.Error;
    if (sequence === null || bytes.length > 16_384) throw new Error("media-export.failed");
    const fault = decodeFaultFromWire(bytes, decodePackValue);
    if (!fault || typeof fault.message !== "string" || typeof fault.code !== "string" || !/^[a-z0-9][a-z0-9_.-]{0,127}$/.test(fault.code)) throw new Error("media-export.failed");
    if (terminalPoll && fault.origin === "app" && isFaultNoticeCode(fault.code)) throw new MediaExportTerminalFault(fault);
    throw new SemioFaultError(fault);
  }
  if (replies.length !== 1) throw new Error(replies.length === 0 ? "media-export.missing-reply" : "media-export.ambiguous-reply");
  return replies[0]!;
}

/** 📡️ Adapts the canonical channel replies for every renderer's media runner. */
export function mediaTransportPort(requireChannel: (instanceId: number) => Pick<AppChannelClient, "submitMediaExport" | "pollMediaExport" | "cancelMediaExport" | "takeMediaExportChunk">): MediaTransportPort {
  return {
    submitMediaExport: async (instanceId, port, parentDocumentId, revision, variant = 0, windowId, windowConfigGeneration, checkpoint) => {
      if ((windowId === undefined) !== (windowConfigGeneration === undefined) || parseMediaExportPort(port).windowId !== null) throw new Error("media-export.window-scope");
      const scopedPort = windowId === undefined ? port : qualifyMediaExportPort(port, windowId, windowConfigGeneration!);
      const result = reply(await requireChannel(instanceId).submitMediaExport(scopedPort, parentDocumentId, revision, checkpoint ?? null, variant), (frame) => "MediaExportSubmitted" in frame ? frame.MediaExportSubmitted : undefined);
      assertMediaExportAuthority(result.handle, { app_instance_id: instanceId, parent_document_id: parentDocumentId, base_revision: revision });
      return result.handle;
    },
    pollMediaExport: async (instanceId, authority) => {
      assertMediaExportAuthority(authority, { app_instance_id: instanceId });
      const { in_reply_to, ...status } = reply(await requireChannel(instanceId).pollMediaExport(authority), (frame) => "MediaExportStatus" in frame ? frame.MediaExportStatus : undefined, true);
      assertMediaExportAuthority(status.handle, authority);
      return status;
    },
    cancelMediaExport: async (instanceId, authority) => {
      assertMediaExportAuthority(authority, { app_instance_id: instanceId });
      reply(await requireChannel(instanceId).cancelMediaExport(authority), (frame) => "Done" in frame ? frame.Done : undefined);
    },
    takeMediaExportChunk: async (instanceId, authority) => {
      assertMediaExportAuthority(authority, { app_instance_id: instanceId });
      const result = reply(await requireChannel(instanceId).takeMediaExportChunk(authority), (frame) => "MediaExportChunk" in frame ? frame.MediaExportChunk : undefined);
      assertMediaExportAuthority(result.handle, authority);
      return { handle: result.handle, data: new Uint8Array(result.data), terminal: result.terminal };
    },
  };
}
