import {join} from "node:path";
import type {SnapshotAdvancePortsV1} from "../../🟦️.ts";

/** 🔌️ The seams of a kept snapshot over a scratch directory: its own base and journal, no change feed, no dependency links. */
export const keptPortsV1=(directory:string):SnapshotAdvancePortsV1&{store:string;base:string}=>({base:join(directory,"base"),store:join(directory,"store"),heavyMembers:["🔌️plugins"],link:async()=>{},feed:async()=>undefined}) as never;
