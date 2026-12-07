type Words=Readonly<{en:string;de:string}>;
/** 🪦️ Why the service a plan request was connected to ended. */
export type ServiceEndCauseV1=Readonly<{kind:"replaced";next?:string}|{kind:"warden"|"lost";detail:Words}>;
export function serviceEndCauseV1(facts:Readonly<{reason?:string;connected?:string;settled?:string;warden?:Words;exit?:string}>):ServiceEndCauseV1;
export function serviceEndMessageV1(cause:ServiceEndCauseV1,limits:Readonly<{count:number;limit:number}>):Readonly<Record<string,string>>;
export function wardenCauseOfServiceV1(pid:number):Promise<Words|undefined>;
