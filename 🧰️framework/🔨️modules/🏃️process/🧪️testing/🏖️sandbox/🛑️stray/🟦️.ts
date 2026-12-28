import {realpathSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1} from "../../../🏗️build/🏠️machine-state/🟦️.ts";

/** 🛑️ Where the machine state of a temporary folder made in `parent` would be written outside of that folder, by the environment alone and without touching a store; `undefined` when it stays inside. `placed` names further places the environment gives a store of the test. @see ../../../🏗️build/🏠️machine-state/🟦️.ts */
export function strayTestStateV1(parent:string,placed:readonly (string|undefined)[]=[]):string|undefined{
 let real=resolve(parent);try{real=realpathSync(real);}catch{}
 const root=join(real,"own"),places=[...MACHINE_STATE_PROTOCOL_V1.shared.prefixes,".cache/f"].map(prefix=>machinePathV1(root,...prefix.split("/")));
 return placed.find(place=>place!==undefined)??places.find(place=>!place.startsWith(root+sep));
}

/** 🚫️ Ends a test file before its first write when {@link strayTestStateV1} finds such a place. On 26 December 2026 a test emptied the live anchor of a cache partition that way. */
export function requireOwnTestStateV1(...input:Parameters<typeof strayTestStateV1>):void{
 const stray=strayTestStateV1(...input);
 if(stray!==undefined)throw Error(`This test would write to ${stray}, outside its temporary folder, and refuses to run; start it with SEMIO_MACHINE_STATE_DIRECTORY and SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT unset. / Dieser Test würde nach ${stray} schreiben, außerhalb seines temporären Ordners, und läuft nicht; ohne SEMIO_MACHINE_STATE_DIRECTORY und SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT starten.`);
}
