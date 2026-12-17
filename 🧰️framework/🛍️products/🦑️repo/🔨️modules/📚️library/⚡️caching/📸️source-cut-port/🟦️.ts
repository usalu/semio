import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 📸️ The held source cut of a development command: the folder it freezes and its digest. */
export type PlaygroundSourceCutV1=Readonly<{version:1;sourceRoot:string;sourceDigest:string}>;
/** 🪟️ The owned overlay of a held source cut. */
export type PlaygroundSourceOverlayV1=Readonly<{version:1;root:string;sourceDigest:string}>;
/** 🪟️ The retained preparation overlay of a held source cut. */
export type RetainedPlaygroundPreparationOverlayV1=Readonly<{version:1;workspace:string;sourceRoot:string;sourceDigest:string;overlayRoot:string}>;

/** 🔌️ What the framework asks of the held source cuts: it proves a cut value is the exact cut of an invocation (and of a lease control), so the framework never imports the development product that holds the cuts. */
export type SourceCutPortV1=Readonly<{
 requireOwned(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):PlaygroundSourceCutV1;
 isRetained(invocation:ScriptInvocation,value:unknown):boolean;
 requireReceived(invocation:ScriptInvocation,value:unknown):PlaygroundSourceCutV1;
 requireReceivedControl(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):void;
}>;

let registered:SourceCutPortV1|undefined;

/** 🔌️ The development side registers the port when it is loaded; a cut can only exist where it was registered.
 * @see ../../🎛️commands/🛠️dev/📸️cut/🟦️.ts */
export function registerSourceCutPortV1(port:SourceCutPortV1):void{registered=port;}

/** 🔌️ The registered port; without one no cut was ever issued, so every cut is refused (in English and German). */
export function requireSourceCutPortV1():SourceCutPortV1{
 if(registered===undefined)throw Error("No source cut is held in this process. / Kein Quellschnitt wird in diesem Prozess gehalten.");
 return registered;
}
