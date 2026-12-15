/** 🦀️ Cargo preparation control: the progress and cancellation contract a controlled workspace or preparation phase runs under, held apart so custody and the owner share it without importing each other.
 * @see ../🟦️.ts — the preparation owner
 */
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {OwnedCommandOptions} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

/** 📈️ One bounded unit of Cargo workspace work the control is told about. */
export type CargoWorkspaceProgressV1=Readonly<{operation:"state"|"presence"|"list"|"text"|"recipe"|"program"|"current"|"settle"|"capture-program"|"resolve-program"|"current-input";path:string;completedOperations:number}>;
/** 🏷️ The public label of one progress unit: the phase and the count of completed operations, never the private path. Pure and language-agnostic.
 * @see ./🧬️schema.json */
export function cargoWorkspaceProgressLabelV1(progress:CargoWorkspaceProgressV1):string{return "cargo:preparation:"+progress.operation+":"+progress.completedOperations;}
/** 🎛️ Progress and cancellation of a controlled Cargo workspace operation. */
export interface CargoWorkspaceControlV1 {readonly signal:AbortSignal;advance(progress:CargoWorkspaceProgressV1):Promise<void>;}
/** 🛠️ The control of a Cargo preparation phase: the lease it runs under and the budget and options of its child processes. */
export interface CargoPreparationControlV1 extends CargoWorkspaceControlV1 {readonly leaseControl:ResourceLeaseControl;childBudget(requestedMilliseconds:number):number;childOptions(environment:Readonly<Record<string,string|undefined>>):OwnedCommandOptions&{readonly signal:AbortSignal;readonly output:NonNullable<OwnedCommandOptions["output"]>};}
