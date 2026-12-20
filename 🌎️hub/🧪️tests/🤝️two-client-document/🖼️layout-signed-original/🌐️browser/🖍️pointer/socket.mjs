/** 🔌 Finds a document Welcome on the same socket as its Hello. */
export function documentSocket(sent, received, documentId) {
  return sent.find(({ socket, frame }) => frame.SocketHelloV1 && received.some(entry => entry.socket === socket && entry.frame.Welcome?.server_frontier?.document_id === documentId))?.socket ?? null;
}

/** 🧾 Requires persistence and exclusively accepted applied outcomes for a witnessed batch. */
export function acceptedPersistedStagesV1(stages) {
  if (!Array.isArray(stages) || !stages.includes("Persisted")) return false;
  const applied = stages.filter(stage => stage && typeof stage === "object" && Object.hasOwn(stage, "Applied"));
  return applied.length > 0 && applied.every(stage => stage.Applied?.outcome === "Accepted");
}

/** 🧾 Finds a persisted, applied batch for this document on the witnessed socket. */
export function persistedDocumentBatch(sent, received, socket, documentId, actor) {
  for (const entry of sent) {
    const batch = entry.socket === socket && entry.frame?.Commands;
    if (!batch || !Number.isSafeInteger(batch.batch_id) || batch.batch_id < 0 || !batch.envelopes?.length || batch.envelopes.some(envelope => envelope.document_id !== documentId || (actor && envelope.actor !== actor))) continue;
    const acks = received.filter(item => item.socket === socket && item.frame?.Ack?.batch_id === batch.batch_id && item.frame.Ack.frontier?.document_id === documentId).map(item => item.frame.Ack);
    const stages = acks.flatMap(ack => ack.stages ?? []);
    if (acceptedPersistedStagesV1(stages)) return { batch_id: batch.batch_id, frontier: acks.at(-1).frontier, mutations: batch.envelopes.map(envelope => envelope.mutation_id) };
  }
  return null;
}

/** 🪪 Qualifies the document socket route and its own Hub-issued Session actor. */
export function documentSocketIdentity(socket, received, hubOrigin, spaceId, documentId) {
  const url = new URL(socket.url());
  const hub = new URL(hubOrigin);
  const protocol = hub.protocol === "https:" ? "wss:" : hub.protocol === "http:" ? "ws:" : "";
  const surface = url.searchParams.get("surface");
  if (url.protocol !== protocol || url.host !== hub.host || url.pathname !== "/scopes/" + encodeURIComponent(spaceId + "/" + documentId) + "/document/ws" || !surface) return null;
  const sessions = received.filter(entry => entry.socket === socket && typeof entry.frame?.Session?.actor === "string" && entry.frame.Session.actor).map(entry => entry.frame.Session.actor);
  return sessions.length === 1 ? { actor: sessions[0], surface } : null;
}
