/** 📦️ `@semio-tech/framework-replication` — package glue (reexports only). */
export { BLOB_GET_MAXIMUM, BLOB_MISSING_REFUSAL_CODE, BLOB_QUERY_MAXIMUM, PRESENCE_PRINCIPAL_KINDS, decodeClientFrame, decodePresenceInteraction, decodePresencePeer, decodeServerFrame, encodeClientFrame, encodeDocumentBackboneEnvelopeBatchExact, encodePresenceHistoryEdit, encodePresenceInteraction, encodePresencePeer, encodePresenceToolRun, encodeServerFrame, historyTransitionId } from "../../🟦️.ts";
export type { ArtifactPresencePeer, ArtifactPresencePrincipalKind, MutationEnvelope, ServerFrame, WireArtifactBootstrap, WireBlobEncoding, WireBlobReply, WireBlobRequest, WireFrontierSummary, WireMutationEnvelope } from "../../🟦️.ts";
export * from "../../🟦️.ts";
export { decodeUploadClient, decodeUploadServer, encodeUploadClient, encodeUploadServer } from "../../📡️wire/🧬️original/📥️upload.ts";
export type { UploadClient, UploadServer } from "../../📡️wire/🧬️original/📥️upload.ts";
export { decodeOriginalClient, decodeOriginalServer, encodeOriginalClient, encodeOriginalServer } from "../../📡️wire/🧬️original/📖️read.ts";
export type { OriginalClient, OriginalServer } from "../../📡️wire/🧬️original/📖️read.ts";
