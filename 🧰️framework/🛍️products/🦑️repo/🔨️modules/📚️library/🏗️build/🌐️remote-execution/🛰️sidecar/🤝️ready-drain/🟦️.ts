import protocol from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🤝️ Messages on the dedicated supervised readiness child channel. */
export const READY_DRAIN_V1=Object.freeze({request:protocol.request,acknowledgment:protocol.acknowledgment});

/** 🚦️ Acknowledges only after the readiness loop reaches its gate and tracked steps settle. */
export const readyDrainAcknowledgableV1=(gate:boolean,running:number):boolean=>gate&&running===0;
