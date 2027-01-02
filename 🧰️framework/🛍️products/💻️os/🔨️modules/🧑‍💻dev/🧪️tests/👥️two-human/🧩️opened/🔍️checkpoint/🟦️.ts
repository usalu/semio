import { parseBrowserDocumentQueryOwner, sameBrowserDocumentQuery, type BrowserDocumentQueryMailbox, type BrowserDocumentQueryOwner } from "@semio-tech/framework/browser-bundle/document-query";

export type MountedCheckpointOwnerV1 = Readonly<{
  owner: BrowserDocumentQueryOwner;
  actor: object;
  session: object;
  mailbox: Pick<BrowserDocumentQueryMailbox, "query">;
  current(): boolean;
}>;

export type CheckpointObservationV1 = Readonly<{
  spaceId: string;
  documentId: string;
  checkpointId: string;
  descriptorDigestV1: string;
  head: number;
  aggregateSha256: string;
}>;

const capability = "semio.document.checkpoint-observe.v1";
const fields = ["spaceId", "documentId", "checkpointId", "descriptorDigestV1", "head", "aggregateSha256"].sort();

/** 🔎️ Parses only the bounded nonsecret evidence emitted by the mounted worker. */
export function parseCheckpointObservationV1(answer: string, scope: Readonly<{spaceId:string;documentId:string}>): CheckpointObservationV1 {
  if (new TextEncoder().encode(answer).byteLength > 2048) throw Error("checkpoint.answer");
  const value: unknown = JSON.parse(answer);
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).sort().join(",") !== fields.join(",")) throw Error("checkpoint.fields");
  const x = value as Record<string, unknown>;
  if (x.spaceId !== scope.spaceId || x.documentId !== scope.documentId ||
      typeof x.head !== "number" || !Number.isSafeInteger(x.head) || x.head < 0 ||
      [x.checkpointId,x.descriptorDigestV1,x.aggregateSha256].some(v => typeof v !== "string" || !/^[0-9a-f]{64}$/u.test(v))) throw Error("checkpoint.evidence");
  return x as unknown as CheckpointObservationV1;
}

/** 🪪️ Correlates two independently owned mounted query mailboxes at one converged checkpoint. */
export async function observeConvergedCheckpointsV1(scope: Readonly<{spaceId:string;documentId:string}>, a: MountedCheckpointOwnerV1, b: MountedCheckpointOwnerV1, signal: AbortSignal): Promise<Readonly<{a:CheckpointObservationV1;b:CheckpointObservationV1}>> {
  const selected = {spaceId:scope.spaceId,documentId:scope.documentId};
  const owners = [parseBrowserDocumentQueryOwner(a.owner), parseBrowserDocumentQueryOwner(b.owner)] as const;
  const held = [a,b].map(holder => ({actor:holder.actor,session:holder.session,mailbox:holder.mailbox}));
  if (!scope.spaceId || !scope.documentId || a === b || a.actor === b.actor || a.session === b.session || a.mailbox === b.mailbox ||
      owners[0].clientInstanceId === owners[1].clientInstanceId || owners.some(owner => owner.spaceId !== scope.spaceId || owner.documentId !== scope.documentId)) throw Error("checkpoint.owners");
  const controller = new AbortController();
  const combined = AbortSignal.any([signal, controller.signal]);
  const current = (holder:MountedCheckpointOwnerV1, owner:BrowserDocumentQueryOwner, index:number) => {
    combined.throwIfAborted();
    if (holder.actor !== held[index]!.actor || holder.session !== held[index]!.session || holder.mailbox !== held[index]!.mailbox || !holder.current() || !sameBrowserDocumentQuery(owner, holder.owner)) throw Error("checkpoint.retired");
  };
  const observe = async (holder:MountedCheckpointOwnerV1, owner:BrowserDocumentQueryOwner, index:number) => {
    current(holder,owner,index);
    const result = await holder.mailbox.query(owner,capability,"{}",combined);
    current(holder,owner,index);
    if (!result || result.outcome !== "answered" || result.answer === undefined || !sameBrowserDocumentQuery(owner,result.owner)) throw Error("checkpoint.refused");
    return parseCheckpointObservationV1(result.answer,selected);
  };
  try {
    const [left,right] = await Promise.all([observe(a,owners[0],0),observe(b,owners[1],1)]);
    current(a,owners[0],0); current(b,owners[1],1);
    if (left.checkpointId !== right.checkpointId || left.descriptorDigestV1 !== right.descriptorDigestV1 || left.head !== right.head || left.aggregateSha256 !== right.aggregateSha256) throw Error("checkpoint.diverged");
    return {a:left,b:right};
  } finally { controller.abort(); }
}
