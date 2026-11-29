/** 🧮️ The rows of the report of retained memory for the state a build carries from wave to wave. */
export function carryCollectionsV1(carry:Readonly<Record<string,unknown>>,wave:Readonly<Record<string,unknown>>|undefined):readonly Readonly<{name:string;entries:number;bytes?:number;sample?:()=>unknown}>[];
