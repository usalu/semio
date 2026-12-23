/** 🧩️ Public `@semio-tech/framework/actor/wire-turn` entry: explicit re-exports of the source module that owns each member. */
export { CLAIMED_DOWNLOAD_HANDLE, CLAIMED_DOWNLOAD_MARKER_PREFIX, claimedDownloadMetadata, parseClaimedDownloadMetadata } from "@semio-tech/framework-actor/wire-turn";
export { wireDownloadMediaExport, wireEffectToFriendly, wireExtensionInvocation, wireHostEffect, wireIconRenderExport, wireMediaExportEncoding, wireOptionValue, wireRespondAnswer, wireVideoRenderExport } from "@semio-tech/framework-actor/wire-turn";
export type { WireVariant } from "@semio-tech/framework-actor/wire-turn";
export { INBOUND_REQUEST_TURN_BUDGET, driveInboundRequest } from "../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts";
export { decodeActorSurfaceViewReceipt } from "../../../../🔨️modules/🎭️actor/🚪️lifetime/🎯️surface-view/🟦️.ts";
export { TYPED_OPERATION_ACK_MAGIC, TYPED_OPERATION_LANE_FAULT, TYPED_OPERATION_LANE_HOST_CANCEL, TYPED_OPERATION_LANE_TERMINAL, TYPED_OPERATION_PAGE_MAGIC, WIRE_SEND_MESSAGE_ROUTED_TARGETS, drainTypedOperationBatches, drainTypedOperationTurns, isRoutedWireSendMessage, leftoverShellInvocationFrames, shellFrameBytes, typedOperationAcknowledgements, typedOperationDiagnosticFragment, typedOperationResult, wireSendMessageTargetTag, wireTurnStatusTag } from "../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
export type { TypedOperationToken } from "../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
