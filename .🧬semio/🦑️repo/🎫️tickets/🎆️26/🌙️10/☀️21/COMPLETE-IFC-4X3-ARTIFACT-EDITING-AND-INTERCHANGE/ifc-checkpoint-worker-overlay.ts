/** 🧩 Produces a guarded in-memory dispatch candidate for the existing worker. */
export function checkpointWorkerOverlayV1(source: string): string {
  const route = 'request.kind === "document-settle"';
  const branch = '    case "document-settle":\n      void settleDocumentForRoleV1(request);\n      break;';
  const replace = (value: string, before: string, after: string) => {
    if (value.split(before).length !== 2) throw Error("checkpoint-overlay.preimage");
    return value.replace(before, after);
  };
  if (source.includes('case "checkpoint-observe":')) throw Error("checkpoint-overlay.already-applied");
  source = replace(source, route, 'request.kind === "checkpoint-observe" || request.kind === "checkpoint-cancel" || ' + route);
  return replace(source, branch, '    case "checkpoint-observe":\n      void observeCheckpointForRoleV1(request);\n      break;\n    case "checkpoint-cancel":\n      cancelCheckpointForRoleV1(request);\n      break;\n' + branch);
}
