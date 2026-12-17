import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🕰️ A host observation is usable for new capacity only within its bounded trust window. */
export const hostSampleFreshV1=(atMs:number,nowMs:number):boolean=>Number.isSafeInteger(atMs)&&Number.isSafeInteger(nowMs)&&atMs>=0&&nowMs>=atMs&&nowMs-atMs<=schema.definitions.Protocol.const.staleSampleMilliseconds;
