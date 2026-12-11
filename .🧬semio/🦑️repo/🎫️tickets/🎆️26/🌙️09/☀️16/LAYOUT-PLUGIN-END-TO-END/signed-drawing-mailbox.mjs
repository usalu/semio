/** 📨 Matches a guest-applied action to its exact signed actor and mailbox owner. */
export function acceptedAction(request, reply, scope) {
  const fields = ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "surfaceRevision", "actionSequence", "clientInstanceId"];
  return request?.kind === "browser-actor-action" && reply?.kind === "browser-actor-action-result" && reply.outcome === "guest-applied" &&
    request.scope?.spaceId === scope.spaceId && request.scope?.documentId === scope.documentId &&
    reply.scope?.spaceId === scope.spaceId && reply.scope?.documentId === scope.documentId &&
    fields.every(field => request[field] !== undefined && request[field] !== null && request[field] === reply[field]);
}
