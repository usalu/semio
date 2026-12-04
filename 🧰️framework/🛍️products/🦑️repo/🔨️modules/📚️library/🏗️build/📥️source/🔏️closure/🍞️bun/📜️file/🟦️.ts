import {sourceClosureLoaderV1} from "../🟦️.ts";
import {buildSchedulingOverlaySuffixV1,buildSchedulingPrefixesV1} from "../../🗓️scheduling/🟦️.ts";

/** 📁️ Executes an immutable file snapshot with its checksum-bound scheduling overlay. */
export const buildSourceClosureLoaderV1=sourceClosureLoaderV1(false,{prefixes:buildSchedulingPrefixesV1(),suffix:buildSchedulingOverlaySuffixV1});
