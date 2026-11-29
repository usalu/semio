import{MACHINE_STATE_PROTOCOL_V1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 🚫️ Isolates this test process from the machine state a gate declares for it: a landing gate runs the tests of an overlay with `SEMIO_MACHINE_STATE_DIRECTORY` naming the live `.cache`, which moves every `.cache/…` path of a root that does not lie inside it (a temporary directory, the private repository below the overlay) into the live store, where the test fence refuses it. A test of the cache budget builds its own roots and states its own paths, so it removes the declaration once, at the top of its file, before it creates any root; the machine state of the machine is read again by every other process. Returns the declaration it removed, `undefined` when there was none.
 * @see ../../🏗️build/🚉️land/🔬️gates/🟦️.ts */
export function isolateTestFromMachineStateV1():string|undefined{
 const name=MACHINE_STATE_PROTOCOL_V1.environment,declared=process.env[name];
 delete process.env[name];return declared;
}
