/** 🚫 Refuses a transfer until the reservation owns its issued loan and guest crossing. */
export function unavailableOriginalMediaReply(request: { spaceId: string; documentId: string; clientInstanceId: string; requestId: string }) {
  return { kind: "signed-original-media-reply" as const, spaceId: request.spaceId, documentId: request.documentId, clientInstanceId: request.clientInstanceId, requestId: request.requestId, status: "refused" as const, mutationCount: 0, hostEffects: [], historyPatches: [] };
}
