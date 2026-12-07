type Sink=Readonly<{write(text:string):unknown}>;
type Identity=Readonly<{root?:string;state?:string}>;
type ServiceRow=Readonly<{pid:number;implementation:string;startMs?:number;startedAt?:number;busy?:number;stopping?:boolean;identity?:Identity}>;
/** 🔎 Selects the newest live descriptor for the same checkout and machine state. */
export function statusImplementationV1(options:Readonly<{identity:Identity;rows:readonly ServiceRow[];alive:(pid:number,startMs?:number)=>boolean}>):string|undefined;
/** 🖨️ Renders the existing status contract for a requested implementation. */
export function renderHostStatusV1(options:Readonly<{args:readonly string[];implementation:string|undefined;status:()=>Promise<unknown>;listed:()=>readonly ServiceRow[];print:(text:string)=>void;say:(key:string,fields:Readonly<Record<string,unknown>>)=>string}>):Promise<number>;
/** 📊 Observes a live generation without capturing the current source graph. */
export function runReadOnlyHostStatusV1(options:Readonly<{root:string;args:readonly string[];languages:readonly string[];environment?:Readonly<Record<string,string|undefined>>;platform?:string;stdout?:Sink;stderr?:Sink;signal?:AbortSignal}>):Promise<number>;
