/** 🧮️ The rows of the report of retained memory for the state a build carries from wave to wave. */
export function carryCollectionsV1(carry:Readonly<Record<string,unknown>>,wave:Readonly<Record<string,unknown>>|undefined):readonly Readonly<{name:string;entries:number;bytes?:number;sample?:()=>unknown}>[];
/** 🧾️ The stub rows of an owner table, rebuilt only for the owners that changed since the table of the last call. */
export function stubRowsV1<Row extends Readonly<Record<string,unknown>>>(held:Readonly<{source:Readonly<Record<string,Row>>;rows:Readonly<Record<string,Readonly<Record<string,unknown>>>>}>|undefined,owners:Readonly<Record<string,Row>>):Readonly<{source:Readonly<Record<string,Row>>;rows:Record<string,Readonly<Record<string,unknown>>>}>;
