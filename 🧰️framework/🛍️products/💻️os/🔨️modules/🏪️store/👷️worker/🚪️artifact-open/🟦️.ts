import { localAtomicDocumentFrames } from "../🧩️atomic-document-relay/🟦️.ts";
import { parseDocumentBackboneTransportMessage } from "../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import type { ArtifactActorConfig } from "../../../../🟦️";

import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { createTrackedFolderRevalidatorV1 } from "../📁️folder/🧭️tracked-revalidation/🟦️.ts";
import { documentRuntimeKeyForConfig, hubBinding } from "../🧩️actor-wire-helpers/🟦️.ts";
import { newArtifactState, retireArtifactBeforeReplacement } from "../♻️artifact-lifecycle/🟦️.ts";
import { type ArtifactState, artifactScope, artifacts, emitEvent, post } from "../🧾️document-state/🟦️.ts";
import { notePeerEdits, releaseStoredPeerEdits, type PeerStoredMessageV1 } from "../🤝️peer-edits/🟦️.ts";
import { foldRemoteConfigFacet, seedConfigFacet } from "../🗂️config-lane/🟦️.ts";
import { pollFolderOnce, watchFolder } from "../📁️folder/🟦️.ts";
import { documentSocketGrantTestIssue } from "../🔐️hub-session/🟦️.ts";
import { documentSharingKeyV1 } from "../🪪️sharing-key/🟦️.ts";
import { connectHub } from "../🔌️hub-connection/🟦️.ts";
import { restoreFolderOutbox } from "../📮️hub-outbox/🔁️restore/🟦️.ts";
import { archiveBinding } from "../🚦️document-status/🟦️.ts";
import { acknowledgeStoredFolderMutationsV1 } from "../📁️folder/✍️write/🟦️.ts";

export function openArtifact(request: ArtifactActorConfig & { readonly clientInstanceId?: string }): void {
  const config: ArtifactActorConfig = request;
  const hub = hubBinding(config);
  const runtimeKey = documentRuntimeKeyForConfig(config);
  retireArtifactBeforeReplacement(runtimeKey);
  const channel = new BroadcastChannel(`semio-doc-${documentSharingKeyV1(config.bindings, runtimeKey)}`);
  const state = newArtifactState(config, runtimeKey, channel, request.clientInstanceId ?? crypto.randomUUID());
  artifacts.set(runtimeKey, state);
  listenToPeers(state);
  const folder = archiveBinding(config);
    if (!folder) seedConfigFacet(state, null);
if (folder) {
    state.revalidateFolder = createTrackedFolderRevalidatorV1(state, () => pollFolderOnce(state, folder));
    if (config.watchExternal !== false) watchFolder(state, folder);
    else void state.revalidateFolder();
    void restoreFolderOutbox(state);
  }
  if (hub && hub.requestedSurfaceId === undefined && hub.installedTarget === undefined && documentSocketGrantTestIssue === null) {
    const scope = artifactScope(state);
    post({ kind: "socket-actor-failed", documentId: config.documentId, clientInstanceId: state.openClientInstanceId, ...(scope === undefined ? {} : { scope }), code: "installed-target-unavailable" });
  } else if (hub) {
    connectHub(state, hub);
  }
  emitEvent(state, { kind: "status", ...state.status });
}

/** 👂️ Takes what the other tabs of this document send: their edits, and which edits of this tab the writing tab stored. */
export function listenToPeers(state: ArtifactState): void {
  const noteStoredScope = (ids: readonly string[]) => {
    if (archiveBinding(state.config) !== null) notePeerEdits(state, ids);
  };
  state.channel.onmessage = async (messageEvent) => {
    const value = messageEvent.data;
    if (typeof value === "object" && value !== null && (value as { kind?: unknown }).kind === "stored") {
      releaseStoredPeerEdits(state, (value as PeerStoredMessageV1).ids, covered => acknowledgeStoredFolderMutationsV1(state, covered));
      return;
    }
    if (typeof value === "object" && value !== null && !Array.isArray(value) && (value as { kind?: unknown }).kind === "documentBackbone" && (value as { message?: unknown }).message instanceof Uint8Array) {
      const parsed = parseDocumentBackboneTransportMessage((value as { message: Uint8Array }).message);
      if (parsed.kind === "atomic-part") {
        if (hubBinding(state.config) !== null) throw new Error("atomic backbone: Hub binding does not admit grouped history");
        const sealed = await localAtomicDocumentFrames(state, parsed, "incoming");
        noteStoredScope(sealed?.envelopes.map((envelope) => envelope.mutation_id) ?? []);
        for (const message of sealed?.frames ?? []) {
          emitEvent(state, { kind: "documentBackbone", message });
        }
        return;
      }
      if (parsed.envelopes.length > 0 && parsed.envelopes.every((envelope) => envelope.document_id === state.config.documentId)) {
        noteStoredScope(parsed.envelopes.map((envelope) => envelope.mutation_id));
        emitEvent(state, { kind: "documentBackbone", message: parsed.message });
      }
      return;
    }
    const envelopes = value as MutationEnvelope[];
    if (Array.isArray(envelopes) && envelopes.length > 0) {
      noteStoredScope(envelopes.map((envelope) => envelope.id));
      foldRemoteConfigFacet(state, envelopes);
      emitEvent(state, { kind: "remoteMutations", envelopes });
    }
  };
}
