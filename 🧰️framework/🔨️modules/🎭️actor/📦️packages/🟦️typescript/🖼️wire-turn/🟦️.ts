/** 🖼️ Public entry `@semio-tech/framework-actor/wire-turn`: the explicit surface that importers outside the module use. */
export { CLAIMED_DOWNLOAD_HANDLE, CLAIMED_DOWNLOAD_MARKER_PREFIX, claimedDownloadMetadata, parseClaimedDownloadMetadata } from "../../../🖼️wire-turn/📥️claimed-download/🟦️.ts";
export { wireCancelJob, wireDownloadMediaExport, wireEffectToFriendly, wireExtensionInvocation, wireIconRenderExport, wireMediaExportEncoding, wireOptionValue, wireRespondAnswer, wireSpawnJob, wireVideoRenderExport } from "../../../🖼️wire-turn/🟦️.ts";
export { TYPED_OPERATION_LANE_COMMIT_WITNESS, typedOperationPageAnswerV1, typedOperationResult, wireHostEffect } from "../../../🖼️wire-turn/🔖️turn-result/🟦️.ts";
export { driveSpawnedJob, spawnedJobCompletedEvent, wireJobStep, wireSpawnedJobs } from "../../../🖼️wire-turn/🧵️spawned-job/🟦️.ts";
export type { WireVariant } from "../../../🖼️wire-turn/🔖️turn-result/🟦️.ts";
export type { SpawnedJobPort } from "../../../🖼️wire-turn/🧵️spawned-job/🟦️.ts";
export { decodeWitnessAbandonRequest, decodeWitnessAbandonResponse, decodeWitnessAbandonAccepted, decodeWitnessAbandonSettled, decodeWitnessAbandonRelease, encodeWitnessAbandonRequest, encodeWitnessAbandonResponse, encodeWitnessAbandonAccepted, encodeWitnessAbandonSettled, encodeWitnessAbandonRelease } from "../../../🖼️wire-turn/📬️typed-operation/🛑️abandon/🟦️.ts";
export type { WitnessAbandonKey, WitnessAbandonAction, WitnessAbandonStatus } from "../../../🖼️wire-turn/📬️typed-operation/🛑️abandon/🟦️.ts";
export { encodeWitnessPageAckV1, decodeWitnessPageAckV1 } from "../../../🖼️wire-turn/📬️typed-operation/✅️witness-ack/🟦️.ts";
export type { WitnessPageAckV1 } from "../../../🖼️wire-turn/📬️typed-operation/✅️witness-ack/🟦️.ts";
