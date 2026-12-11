/** 🔌 Finds a document Welcome on the same socket as its Hello. */
export function documentSocket(sent, received, documentId) {
  return sent.find(({ socket, frame }) => frame.SocketHelloV1 && received.some(entry => entry.socket === socket && entry.frame.Welcome?.server_frontier?.document_id === documentId))?.socket ?? null;
}

/** 🧾 Finds a persisted, applied batch for this document on the witnessed socket. */
export function persistedDocumentBatch(sent, received, socket, documentId) {
  for (const entry of sent) {
    const batch = entry.socket === socket && entry.frame?.Commands;
    if (!batch || !batch.envelopes?.length || batch.envelopes.some(envelope => envelope.document_id !== documentId)) continue;
    const acks = received.filter(item => item.socket === socket && item.frame?.Ack?.batch_id === batch.batch_id && item.frame.Ack.frontier?.document_id === documentId).map(item => item.frame.Ack);
    const stages = acks.flatMap(ack => ack.stages ?? []);
    if (stages.includes("Persisted") && stages.some(stage => stage?.Applied?.outcome === "Accepted") && !stages.some(stage => stage?.Applied?.outcome?.Rejected)) return { batch_id: batch.batch_id, frontier: acks.at(-1).frontier, mutations: batch.envelopes.map(envelope => envelope.mutation_id) };
  }
  return null;
}
