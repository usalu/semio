/** 🎛️ App channel command codec: `encodeAppCommand` and `decodeAppCommand` over the tagged app command wire. */

import { decodeLocalInteractionQueryCommand, encodeLocalInteractionQueryCommand, mutationEnvelopeFromWire, mutationEnvelopeToWire, readBytes, readStr, readVarintU64, readVarintU64Exact, readVecBytes, readVecEnvelope, writeBool, writeBytes, writeStr, writeVarintU64, writeVarintU64Exact, writeVecBytes, writeVecEnvelope } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { replicationPackCodec } from "../../🎁️packs/🟦️.ts";
import { type AppCommandValue, type MediaExportHandle, readDocumentArchive, encodeDocumentArchiveWithPrefix, readOptU8, readVecChildPackEntry, readWindowConfigPackEntry, writeOptU8, writeVecChildPackEntry, writeWindowConfigPackEntry } from "../../🪢️wire-contracts/🟦️.ts";
import { APP_COMMAND_TAGS, assertProjectionPageSize, exactMediaExportFrame, readMediaExportHandle, readProjectionReceipt, writeMediaExportHandle, writeProjectionReceipt } from "../🏷️codec-primitives/🟦️.ts";

import {decodeReplayCommandBody,decodeReplayEnvelope,encodeReplayCommandBody,encodeReplayEnvelope} from '../📜️replay-coverage-wire/🟦️.ts';

//#region 🔖️AppChannelCodec
//#region 🔖️Codec
/** 📤️ `tag u8 | fields` — the TS twin of `protocol_channel::encode_app_command` (agreed contract). */
export function encodeAppCommand(cmd: AppCommandValue, checkIngress?: (kind: number, byteLength: number) => unknown): Uint8Array {
  if ("ReplayCoverage" in cmd) {
    const envelope=encodeReplayEnvelope(cmd.ReplayCoverage.seq,encodeReplayCommandBody(cmd.ReplayCoverage.action));
    const encoded=new Uint8Array(1+envelope.length);encoded[0]=APP_COMMAND_TAGS.ReplayCoverage;encoded.set(envelope,1);return encoded;
  }
  const out: number[] = [];
  const archive = "InspectDocumentArchive" in cmd ? [APP_COMMAND_TAGS.InspectDocumentArchive, cmd.InspectDocumentArchive] as const : "LoadDocumentArchive" in cmd ? [APP_COMMAND_TAGS.LoadDocumentArchive, cmd.LoadDocumentArchive] as const : "CopyDocumentArchive" in cmd ? [APP_COMMAND_TAGS.CopyDocumentArchive, cmd.CopyDocumentArchive] as const : "MergeDocumentArchive" in cmd ? [APP_COMMAND_TAGS.MergeDocumentArchive, cmd.MergeDocumentArchive] as const : null;
  if (archive) { out.push(archive[0]); writeVarintU64(out, archive[1].seq); return encodeDocumentArchiveWithPrefix(archive[1].archive, Uint8Array.from(out), (byteLength) => { checkIngress?.(archive[0], byteLength); }); }
  if ("ReadDocumentIdentity" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadDocumentIdentity);
    writeVarintU64Exact(out, cmd.ReadDocumentIdentity.seq);
  } else if ("SubmitMediaExport" in cmd) {
    out.push(APP_COMMAND_TAGS.SubmitMediaExport);
    writeVarintU64Exact(out, cmd.SubmitMediaExport.seq);
    writeStr(out, cmd.SubmitMediaExport.port);
    writeStr(out, cmd.SubmitMediaExport.expected_parent_document_id);
    writeVarintU64Exact(out, cmd.SubmitMediaExport.expected_base_revision);
    writeBool(out,cmd.SubmitMediaExport.checkpoint_id!==null);
    if(cmd.SubmitMediaExport.checkpoint_id!==null)writeStr(out,cmd.SubmitMediaExport.checkpoint_id);
    if (!Number.isInteger(cmd.SubmitMediaExport.variant) || cmd.SubmitMediaExport.variant < 0 || cmd.SubmitMediaExport.variant > 0xffffffff) throw new Error("media-export.variant");
    writeVarintU64(out, cmd.SubmitMediaExport.variant);
  } else if ("BeginProjectionCapture" in cmd) {
    out.push(APP_COMMAND_TAGS.BeginProjectionCapture);
    writeVarintU64Exact(out, cmd.BeginProjectionCapture.seq);
    writeProjectionReceipt(out, cmd.BeginProjectionCapture.receipt);
    writeVarintU64Exact(out, cmd.BeginProjectionCapture.maximum_bytes);
  } else if ("ReadProjectionCapturePage" in cmd) {
    const value = cmd.ReadProjectionCapturePage;
    assertProjectionPageSize(value.maximum_bytes);
    out.push(APP_COMMAND_TAGS.ReadProjectionCapturePage);
    writeVarintU64Exact(out, value.seq);
    writeVarintU64Exact(out, value.operation);
    writeVarintU64Exact(out, value.offset);
    writeVarintU64(out, value.maximum_bytes);
  } else if ("PollProjectionCapture" in cmd || "CancelProjectionCapture" in cmd || "AcknowledgeProjectionCapture" in cmd) {
    const key = "PollProjectionCapture" in cmd ? "PollProjectionCapture" : "CancelProjectionCapture" in cmd ? "CancelProjectionCapture" : "AcknowledgeProjectionCapture";
    const value = (cmd as Record<typeof key, { readonly seq: bigint; readonly operation: bigint }>)[key];
    out.push(APP_COMMAND_TAGS[key]);
    writeVarintU64Exact(out, value.seq);
    writeVarintU64Exact(out, value.operation);
  } else if ("PollMediaExport" in cmd || "CancelMediaExport" in cmd || "TakeMediaExportChunk" in cmd) {
    const key = "PollMediaExport" in cmd ? "PollMediaExport" : "CancelMediaExport" in cmd ? "CancelMediaExport" : "TakeMediaExportChunk";
    const value = (cmd as Record<typeof key, { readonly seq: bigint; readonly handle: MediaExportHandle }>)[key];
    out.push(APP_COMMAND_TAGS[key]);
    writeVarintU64Exact(out, value.seq);
    writeMediaExportHandle(out, value.handle);
  } else if ("ConfigCommand" in cmd) {
    out.push(APP_COMMAND_TAGS.ConfigCommand);
    writeVarintU64(out, cmd.ConfigCommand.seq);
    writeBytes(out, cmd.ConfigCommand.command);
  } else if ("Command" in cmd) {
    out.push(APP_COMMAND_TAGS.Command);
    writeVarintU64(out, cmd.Command.seq);
    writeBytes(out, cmd.Command.command);
    writeBytes(out, cmd.Command.view_state);
  } else if ("CommandText" in cmd) {
    out.push(APP_COMMAND_TAGS.CommandText);
    writeVarintU64(out, cmd.CommandText.seq);
    writeStr(out, cmd.CommandText.line);
  } else if ("ContextMenu" in cmd) {
    out.push(APP_COMMAND_TAGS.ContextMenu);
    writeVarintU64(out, cmd.ContextMenu.seq);
    writeBytes(out, cmd.ContextMenu.request);
  } else if ("ArtifactCommand" in cmd) {
    out.push(APP_COMMAND_TAGS.ArtifactCommand);
    writeVarintU64(out, cmd.ArtifactCommand.seq);
    writeBytes(out, cmd.ArtifactCommand.command);
  } else if ("ApplyEnvelopes" in cmd) {
    out.push(APP_COMMAND_TAGS.ApplyEnvelopes);
    writeVarintU64(out, cmd.ApplyEnvelopes.seq);
    writeVecEnvelope(
      out,
      cmd.ApplyEnvelopes.envelopes.map((envelope, index) => mutationEnvelopeToWire(envelope, { actor: 0, physical_ms: 0, logical: index + 1 }, replicationPackCodec)),
    );
  } else if ("ReadDocument" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadDocument);
    writeVarintU64(out, cmd.ReadDocument.seq);
  } else if ("LoadConfig" in cmd) {
    out.push(APP_COMMAND_TAGS.LoadConfig);
    writeVarintU64(out, cmd.LoadConfig.seq);
    writeBytes(out, cmd.LoadConfig.pack);
    writeBytes(out, cmd.LoadConfig.spr);
  } else if ("ReadConfig" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadConfig);
    writeVarintU64(out, cmd.ReadConfig.seq);
  } else if ("LoadWindowConfig" in cmd) {
    out.push(APP_COMMAND_TAGS.LoadWindowConfig);
    writeVarintU64(out, cmd.LoadWindowConfig.seq);
    writeWindowConfigPackEntry(out, cmd.LoadWindowConfig.entry);
  } else if ("ReadWindowConfigs" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadWindowConfigs);
    writeVarintU64(out, cmd.ReadWindowConfigs.seq);
  } else if ("ReadDocumentArchive" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadDocumentArchive);
    writeVarintU64(out, cmd.ReadDocumentArchive.seq);
  } else if ("PollDocumentArchiveLoad" in cmd) {
    out.push(APP_COMMAND_TAGS.PollDocumentArchiveLoad);
    writeVarintU64(out, cmd.PollDocumentArchiveLoad.seq);
    writeVarintU64Exact(out, cmd.PollDocumentArchiveLoad.operation);
  } else if ("CancelDocumentArchiveLoad" in cmd) {
    out.push(APP_COMMAND_TAGS.CancelDocumentArchiveLoad);
    writeVarintU64(out, cmd.CancelDocumentArchiveLoad.seq);
    writeVarintU64Exact(out, cmd.CancelDocumentArchiveLoad.operation);
  } else if ("AcknowledgeDocumentArchiveLoad" in cmd) {
    out.push(APP_COMMAND_TAGS.AcknowledgeDocumentArchiveLoad);
    writeVarintU64(out, cmd.AcknowledgeDocumentArchiveLoad.seq);
    writeVarintU64Exact(out, cmd.AcknowledgeDocumentArchiveLoad.operation);
  } else if ("MediaIn" in cmd) {
    out.push(APP_COMMAND_TAGS.MediaIn);
    writeVarintU64(out, cmd.MediaIn.seq);
    writeStr(out, cmd.MediaIn.port);
    writeBytes(out, cmd.MediaIn.descriptor);
    writeBytes(out, cmd.MediaIn.data);
  } else if ("MediaOut" in cmd) {
    out.push(APP_COMMAND_TAGS.MediaOut);
    writeVarintU64(out, cmd.MediaOut.seq);
    writeStr(out, cmd.MediaOut.port);
    writeBytes(out, cmd.MediaOut.request);
  } else if ("MediaFingerprint" in cmd) {
    out.push(APP_COMMAND_TAGS.MediaFingerprint);
    writeVarintU64(out, cmd.MediaFingerprint.seq);
    writeStr(out, cmd.MediaFingerprint.port);
  } else if ("PureCommand" in cmd) {
    out.push(APP_COMMAND_TAGS.PureCommand);
    writeVarintU64(out, cmd.PureCommand.seq);
    writeBytes(out, cmd.PureCommand.command);
    writeBytes(out, cmd.PureCommand.head);
  } else if ("LoadChildren" in cmd) {
    out.push(APP_COMMAND_TAGS.LoadChildren);
    writeVarintU64(out, cmd.LoadChildren.seq);
    writeVecChildPackEntry(out, cmd.LoadChildren.entries);
  } else if ("ReadChildren" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadChildren);
    writeVarintU64(out, cmd.ReadChildren.seq);
  } else if ("ReadState" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadState);
    writeVarintU64(out, cmd.ReadState.seq);
    writeBytes(out, cmd.ReadState.query);
  } else if ("ReadDraft" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadDraft);
    writeVarintU64(out, cmd.ReadDraft.seq);
  } else if ("ApplyViewOps" in cmd) {
    out.push(APP_COMMAND_TAGS.ApplyViewOps);
    writeVarintU64(out, cmd.ApplyViewOps.seq);
    writeVarintU64(out, cmd.ApplyViewOps.held);
    writeBytes(out, cmd.ApplyViewOps.config_ops);
    writeBytes(out, cmd.ApplyViewOps.draft_ops);
  } else if ("ReadChildHeads" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadChildHeads);
    writeVarintU64(out, cmd.ReadChildHeads.seq);
  } else if ("ReadHistory" in cmd) {
    out.push(APP_COMMAND_TAGS.ReadHistory);
    writeVarintU64(out, cmd.ReadHistory.seq);
  } else if ("transactionPrepare" in cmd) {
    out.push(APP_COMMAND_TAGS.transactionPrepare);
    writeVarintU64(out, cmd.transactionPrepare.seq);
    writeStr(out, cmd.transactionPrepare.txn_id);
    writeStr(out, cmd.transactionPrepare.mutation_id);
    writeBytes(out, cmd.transactionPrepare.payload);
    writeVecBytes(out, cmd.transactionPrepare.prepared_ops);
    writeBytes(out, cmd.transactionPrepare.origin);
    writeBytes(out, cmd.transactionPrepare.prepared_child_ops);
  } else if ("transactionCommit" in cmd) {
    out.push(APP_COMMAND_TAGS.transactionCommit);
    writeVarintU64(out, cmd.transactionCommit.seq);
    writeStr(out, cmd.transactionCommit.txn_id);
  } else if ("transactionRollback" in cmd) {
    out.push(APP_COMMAND_TAGS.transactionRollback);
    writeVarintU64(out, cmd.transactionRollback.seq);
    writeStr(out, cmd.transactionRollback.txn_id);
  } else if ("transactionUndo" in cmd) {
    out.push(APP_COMMAND_TAGS.transactionUndo);
    writeVarintU64(out, cmd.transactionUndo.seq);
    writeStr(out, cmd.transactionUndo.group_id);
  } else if ("transactionRedo" in cmd) {
    out.push(APP_COMMAND_TAGS.transactionRedo);
    writeVarintU64(out, cmd.transactionRedo.seq);
    writeStr(out, cmd.transactionRedo.group_id);
  } else if ("openArtifact" in cmd) {
    out.push(APP_COMMAND_TAGS.openArtifact);
    writeVarintU64(out, cmd.openArtifact.seq);
    writeStr(out, cmd.openArtifact.artifact_ref);
    out.push(cmd.openArtifact.role);
    writeStr(out, cmd.openArtifact.plugin_id);
    writeStr(out, cmd.openArtifact.app_id);
  } else if ("setDefaultApp" in cmd) {
    out.push(APP_COMMAND_TAGS.setDefaultApp);
    writeVarintU64(out, cmd.setDefaultApp.seq);
    writeStr(out, cmd.setDefaultApp.artifact_kind);
    writeStr(out, cmd.setDefaultApp.standard);
    writeStr(out, cmd.setDefaultApp.subset);
    out.push(cmd.setDefaultApp.role);
    writeStr(out, cmd.setDefaultApp.plugin_id);
    writeStr(out, cmd.setDefaultApp.app_id);
  } else if ("clearDefaultApp" in cmd) {
    out.push(APP_COMMAND_TAGS.clearDefaultApp);
    writeVarintU64(out, cmd.clearDefaultApp.seq);
    writeStr(out, cmd.clearDefaultApp.artifact_kind);
    writeStr(out, cmd.clearDefaultApp.standard);
    writeStr(out, cmd.clearDefaultApp.subset);
    out.push(cmd.clearDefaultApp.role);
  } else if ("setMergePolicy" in cmd) {
    out.push(APP_COMMAND_TAGS.setMergePolicy);
    writeVarintU64(out, cmd.setMergePolicy.seq);
    out.push(cmd.setMergePolicy.policy);
  } else if ("resolveConflict" in cmd) {
    out.push(APP_COMMAND_TAGS.resolveConflict);
    writeVarintU64(out, cmd.resolveConflict.seq);
    writeStr(out, cmd.resolveConflict.conflict_id);
    out.push(cmd.resolveConflict.resolution);
  } else if ("readConflicts" in cmd) {
    out.push(APP_COMMAND_TAGS.readConflicts);
    writeVarintU64(out, cmd.readConflicts.seq);
  } else if ("LocalInteractionQuery" in cmd) {
    out.push(APP_COMMAND_TAGS.LocalInteractionQuery);
    writeVarintU64(out, cmd.LocalInteractionQuery.seq);
    writeBytes(out, Array.from(encodeLocalInteractionQueryCommand(cmd.LocalInteractionQuery.command)));
  } else if ("presence" in cmd) {
    out.push(APP_COMMAND_TAGS.presence);
    writeVarintU64(out, cmd.presence.seq);
    writeOptU8(out, cmd.presence.own_color);
    writeVecBytes(out, cmd.presence.peers);
  } else {
    throw new Error("encodeAppCommand: unrecognized command variant");
  }
  return new Uint8Array(out);
}

/** 📥️ Inverse of {@link encodeAppCommand} — the TS twin of `protocol_channel::decode_app_command`. */
export function decodeAppCommand(bytes: Uint8Array): AppCommandValue {
  if (bytes.length === 0) throw new Error("decodeAppCommand: empty frame");
  const pos: [number] = [1];
  switch (bytes[0]) {
    case APP_COMMAND_TAGS.ReadDocumentIdentity: {
      const seq = readVarintU64Exact(bytes, pos);
      if (pos[0] !== bytes.length) throw new Error("document identity: trailing command bytes");
      return { ReadDocumentIdentity: { seq } };
    }
    case APP_COMMAND_TAGS.SubmitMediaExport:
      return exactMediaExportFrame(bytes, pos, { SubmitMediaExport: {
        seq: readVarintU64Exact(bytes, pos),
        port: readStr(bytes, pos),
        expected_parent_document_id: readStr(bytes, pos),
        expected_base_revision: readVarintU64Exact(bytes, pos),
        checkpoint_id: readCheckpointSelection(bytes, pos),
        variant: readMediaVariant(bytes, pos),
      } });
    case APP_COMMAND_TAGS.PollMediaExport:
      return exactMediaExportFrame(bytes, pos, { PollMediaExport: { seq: readVarintU64Exact(bytes, pos), handle: readMediaExportHandle(bytes, pos) } });
    case APP_COMMAND_TAGS.CancelMediaExport:
      return exactMediaExportFrame(bytes, pos, { CancelMediaExport: { seq: readVarintU64Exact(bytes, pos), handle: readMediaExportHandle(bytes, pos) } });
    case APP_COMMAND_TAGS.TakeMediaExportChunk:
      return exactMediaExportFrame(bytes, pos, { TakeMediaExportChunk: { seq: readVarintU64Exact(bytes, pos), handle: readMediaExportHandle(bytes, pos) } });
    case APP_COMMAND_TAGS.ConfigCommand:
      return { ConfigCommand: { seq: readVarintU64(bytes, pos), command: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.Command: {
      const seq = readVarintU64(bytes, pos);
      const command = readBytes(bytes, pos);
      const view_state = readBytes(bytes, pos);
      return { Command: { seq, command, view_state } };
    }
    case APP_COMMAND_TAGS.CommandText:
      return { CommandText: { seq: readVarintU64(bytes, pos), line: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.ContextMenu:
      return { ContextMenu: { seq: readVarintU64(bytes, pos), request: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.ArtifactCommand:
      return { ArtifactCommand: { seq: readVarintU64(bytes, pos), command: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.ApplyEnvelopes: {
      const seq = readVarintU64(bytes, pos);
      const wire = readVecEnvelope(bytes, pos);
      return { ApplyEnvelopes: { seq, envelopes: wire.map((envelope) => mutationEnvelopeFromWire(envelope, replicationPackCodec)) } };
    }
    case APP_COMMAND_TAGS.ReplayCoverage: {
      const {seq,body}=decodeReplayEnvelope(bytes,pos);
      return {ReplayCoverage:{seq,action:decodeReplayCommandBody(body)}};
    }
    case APP_COMMAND_TAGS.ReadDocument:
      return { ReadDocument: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.LoadConfig: {
      const seq = readVarintU64(bytes, pos);
      const pack = readBytes(bytes, pos);
      const spr = readBytes(bytes, pos);
      return { LoadConfig: { seq, pack, spr } };
    }
    case APP_COMMAND_TAGS.ReadConfig:
      return { ReadConfig: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.LoadWindowConfig:
      return { LoadWindowConfig: { seq: readVarintU64(bytes, pos), entry: readWindowConfigPackEntry(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadWindowConfigs:
      return { ReadWindowConfigs: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.LoadDocumentArchive:
      return { LoadDocumentArchive: { seq: readVarintU64(bytes, pos), archive: readDocumentArchive(bytes, pos) } };
    case APP_COMMAND_TAGS.InspectDocumentArchive:
      return { InspectDocumentArchive: { seq: readVarintU64(bytes, pos), archive: readDocumentArchive(bytes, pos) } };
    case APP_COMMAND_TAGS.CopyDocumentArchive:
      return { CopyDocumentArchive: { seq: readVarintU64(bytes, pos), archive: readDocumentArchive(bytes, pos) } };
    case APP_COMMAND_TAGS.MergeDocumentArchive:
      return { MergeDocumentArchive: { seq: readVarintU64(bytes, pos), archive: readDocumentArchive(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadDocumentArchive:
      return { ReadDocumentArchive: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.PollDocumentArchiveLoad:
      return { PollDocumentArchiveLoad: { seq: readVarintU64(bytes, pos), operation: readVarintU64Exact(bytes, pos) } };
    case APP_COMMAND_TAGS.CancelDocumentArchiveLoad:
      return { CancelDocumentArchiveLoad: { seq: readVarintU64(bytes, pos), operation: readVarintU64Exact(bytes, pos) } };
    case APP_COMMAND_TAGS.AcknowledgeDocumentArchiveLoad:
      return { AcknowledgeDocumentArchiveLoad: { seq: readVarintU64(bytes, pos), operation: readVarintU64Exact(bytes, pos) } };
    case APP_COMMAND_TAGS.MediaIn: {
      const seq = readVarintU64(bytes, pos);
      const port = readStr(bytes, pos);
      const descriptor = readBytes(bytes, pos);
      const data = readBytes(bytes, pos);
      return { MediaIn: { seq, port, descriptor, data } };
    }
    case APP_COMMAND_TAGS.MediaOut: {
      const seq = readVarintU64(bytes, pos);
      const port = readStr(bytes, pos);
      const request = readBytes(bytes, pos);
      return { MediaOut: { seq, port, request } };
    }
    case APP_COMMAND_TAGS.MediaFingerprint:
      return { MediaFingerprint: { seq: readVarintU64(bytes, pos), port: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.PureCommand:
      return { PureCommand: { seq: readVarintU64(bytes, pos), command: readBytes(bytes, pos), head: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.LoadChildren:
      return { LoadChildren: { seq: readVarintU64(bytes, pos), entries: readVecChildPackEntry(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadChildren:
      return { ReadChildren: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadState:
      return { ReadState: { seq: readVarintU64(bytes, pos), query: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadDraft:
      return { ReadDraft: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.ApplyViewOps:
      return { ApplyViewOps: { seq: readVarintU64(bytes, pos), held: readVarintU64(bytes, pos), config_ops: readBytes(bytes, pos), draft_ops: readBytes(bytes, pos) } };
    case APP_COMMAND_TAGS.ReadChildHeads:
      return { ReadChildHeads: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.BeginProjectionCapture:
      return exactMediaExportFrame(bytes, pos, { BeginProjectionCapture: { seq: readVarintU64Exact(bytes, pos), receipt: readProjectionReceipt(bytes, pos), maximum_bytes: readVarintU64Exact(bytes, pos) } });
    case APP_COMMAND_TAGS.PollProjectionCapture:
      return exactMediaExportFrame(bytes, pos, { PollProjectionCapture: { seq: readVarintU64Exact(bytes, pos), operation: readVarintU64Exact(bytes, pos) } });
    case APP_COMMAND_TAGS.ReadProjectionCapturePage: {
      const value = { seq: readVarintU64Exact(bytes, pos), operation: readVarintU64Exact(bytes, pos), offset: readVarintU64Exact(bytes, pos), maximum_bytes: readVarintU64(bytes, pos) };
      assertProjectionPageSize(value.maximum_bytes);
      return exactMediaExportFrame(bytes, pos, { ReadProjectionCapturePage: value });
    }
    case APP_COMMAND_TAGS.CancelProjectionCapture:
      return exactMediaExportFrame(bytes, pos, { CancelProjectionCapture: { seq: readVarintU64Exact(bytes, pos), operation: readVarintU64Exact(bytes, pos) } });
    case APP_COMMAND_TAGS.AcknowledgeProjectionCapture:
      return exactMediaExportFrame(bytes, pos, { AcknowledgeProjectionCapture: { seq: readVarintU64Exact(bytes, pos), operation: readVarintU64Exact(bytes, pos) } });
    case APP_COMMAND_TAGS.ReadHistory:
      return { ReadHistory: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.transactionPrepare: {
      const seq = readVarintU64(bytes, pos);
      const txn_id = readStr(bytes, pos);
      const mutation_id = readStr(bytes, pos);
      const payload = readBytes(bytes, pos);
      const prepared_ops = readVecBytes(bytes, pos);
      const origin = readBytes(bytes, pos);
      const prepared_child_ops = readBytes(bytes, pos);
      return { transactionPrepare: { seq, txn_id, mutation_id, payload, prepared_ops, origin, prepared_child_ops } };
    }
    case APP_COMMAND_TAGS.transactionCommit:
      return { transactionCommit: { seq: readVarintU64(bytes, pos), txn_id: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.transactionRollback:
      return { transactionRollback: { seq: readVarintU64(bytes, pos), txn_id: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.transactionUndo:
      return { transactionUndo: { seq: readVarintU64(bytes, pos), group_id: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.transactionRedo:
      return { transactionRedo: { seq: readVarintU64(bytes, pos), group_id: readStr(bytes, pos) } };
    case APP_COMMAND_TAGS.openArtifact: {
      const seq = readVarintU64(bytes, pos);
      const artifact_ref = readStr(bytes, pos);
      const role = bytes[pos[0]]!;
      pos[0] += 1;
      const plugin_id = readStr(bytes, pos);
      const app_id = readStr(bytes, pos);
      return { openArtifact: { seq, artifact_ref, role, plugin_id, app_id } };
    }
    case APP_COMMAND_TAGS.setDefaultApp: {
      const seq = readVarintU64(bytes, pos);
      const artifact_kind = readStr(bytes, pos);
      const standard = readStr(bytes, pos);
      const subset = readStr(bytes, pos);
      const role = bytes[pos[0]]!;
      pos[0] += 1;
      const plugin_id = readStr(bytes, pos);
      const app_id = readStr(bytes, pos);
      return { setDefaultApp: { seq, artifact_kind, standard, subset, role, plugin_id, app_id } };
    }
    case APP_COMMAND_TAGS.clearDefaultApp: {
      const seq = readVarintU64(bytes, pos);
      const artifact_kind = readStr(bytes, pos);
      const standard = readStr(bytes, pos);
      const subset = readStr(bytes, pos);
      const role = bytes[pos[0]]!;
      pos[0] += 1;
      return { clearDefaultApp: { seq, artifact_kind, standard, subset, role } };
    }
    case APP_COMMAND_TAGS.setMergePolicy: {
      const seq = readVarintU64(bytes, pos);
      const policy = bytes[pos[0]]!;
      pos[0] += 1;
      return { setMergePolicy: { seq, policy } };
    }
    case APP_COMMAND_TAGS.resolveConflict: {
      const seq = readVarintU64(bytes, pos);
      const conflict_id = readStr(bytes, pos);
      const resolution = bytes[pos[0]]!;
      pos[0] += 1;
      return { resolveConflict: { seq, conflict_id, resolution } };
    }
    case APP_COMMAND_TAGS.readConflicts:
      return { readConflicts: { seq: readVarintU64(bytes, pos) } };
    case APP_COMMAND_TAGS.presence: {
      const seq = readVarintU64(bytes, pos);
      const own_color = readOptU8(bytes, pos);
      const peers = readVecBytes(bytes, pos);
      return { presence: { seq, own_color, peers } };
    }
    case APP_COMMAND_TAGS.LocalInteractionQuery: {
      const seq = readVarintU64(bytes, pos);
      const length = readVarintU64(bytes, pos);
      if (length > 142 || pos[0] + length !== bytes.length) throw new Error("local-interaction.command-envelope");
      const command = decodeLocalInteractionQueryCommand(bytes.subarray(pos[0]));
      return { LocalInteractionQuery: { seq, command } };
    }
    default:
      throw new Error(`decodeAppCommand: unknown tag ${bytes[0]}`);
  }
}
//#endregion 🔖️Codec
//#endregion 🔖️AppChannelCodec

/** 📍️ A selector is either the actual head or one bounded exact checkpoint identity. */
function readCheckpointSelection(bytes:Uint8Array,pos:[number]):string|null{const tag=bytes[pos[0]++];if(tag===0)return null;if(tag!==1)throw Error("media export: invalid checkpoint selector");const id=readStr(bytes,pos);if(id.length===0||[...id].length>512)throw Error("media export: checkpoint identity limit");return id;}

function readMediaVariant(bytes: Uint8Array, pos: [number]): number {
  const variant = readVarintU64(bytes, pos);
  if (!Number.isInteger(variant) || variant < 0 || variant > 0xffffffff) throw new Error("media-export.variant");
  return variant;
}
