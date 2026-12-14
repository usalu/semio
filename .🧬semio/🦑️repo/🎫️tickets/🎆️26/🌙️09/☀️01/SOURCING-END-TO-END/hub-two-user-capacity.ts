import roster from "./hub-two-user-capacity.json";

/** 🧮️ Reads the declared Repo capacity for one actual acceptance role. */
export function capacityForV1(role:keyof typeof roster):Readonly<{megabytes:number;cpu:number}>{return roster[role];}
