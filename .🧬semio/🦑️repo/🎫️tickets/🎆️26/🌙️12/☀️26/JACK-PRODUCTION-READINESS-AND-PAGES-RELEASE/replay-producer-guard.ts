import {processIdentityVerdictV1, type ProcessStartReadV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts';
export const PRODUCER='20261229T152622502Z-37121-ayzr2c';
export const TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/JACK-PRODUCTION-READINESS-AND-PAGES-RELEASE';
export const PRODUCER_START=1798557982253;
export const RUN_START=1798557982502;
export const EXPECTED_COMMAND='repo tools exec --light bun -- '+TICKET+'/flow-after-replay-owner.ts';
export function validTerminal(value:unknown):boolean {
 if(!value||typeof value!=='object'||Array.isArray(value))return false;
 const row=value as Record<string,unknown>;
 return row.version===1&&row.id===PRODUCER&&row.pid===37121&&row.command===EXPECTED_COMMAND&&((row.state==='finished'&&row.exitCode===0)||(row.state==='failed'&&Number.isSafeInteger(row.exitCode)&&row.exitCode!==0))&&row.startedAtMs===RUN_START&&Number.isSafeInteger(row.finishedAtMs)&&(row.finishedAtMs as number)>=(row.startedAtMs as number);
}

export function validRunning(value:unknown):boolean {
 if(!value||typeof value!=='object'||Array.isArray(value))return false;
 const row=value as Record<string,unknown>;
 return row.version===1&&row.id===PRODUCER&&row.pid===37121&&row.command===EXPECTED_COMMAND&&row.state==='running'&&row.exitCode===undefined&&row.finishedAtMs===undefined&&Number.isSafeInteger(row.startedAtMs)&&(row.startedAtMs as number)>0;
}
export function successfulTerminal(value:unknown):boolean {
 return validTerminal(value)&&(value as Record<string,unknown>).state==='finished'&&(value as Record<string,unknown>).exitCode===0;
}

export function validRunningIdentity(value:unknown, observed:ProcessStartReadV1):boolean {
 return validRunning(value)&&processIdentityVerdictV1({pid:37121,startMs:PRODUCER_START},observed)==='same';
}
