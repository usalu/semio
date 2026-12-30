import {describe,expect,it} from "bun:test";
import {SEGMENTED_DOWNLOAD_CONTRACT,SEGMENTED_DOWNLOAD_REFUSAL,admitSegmentedDownloadChunk} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts";
import {registerSegmentedDownloadAndMultiplexingTests} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/📥️segmented-download-and-multiplexing/🟦️.ts";

registerSegmentedDownloadAndMultiplexingTests({describe,expect,it,SEGMENTED_DOWNLOAD_CONTRACT,SEGMENTED_DOWNLOAD_REFUSAL,admitSegmentedDownloadChunk} as never);
