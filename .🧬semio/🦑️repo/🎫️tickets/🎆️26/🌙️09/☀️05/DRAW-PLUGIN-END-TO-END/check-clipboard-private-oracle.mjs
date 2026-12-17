/** 🧪️ Compares a separate XState machine against the shared private-lane outcomes. */
import {createActor,createMachine} from "xstate";
import assert from "node:assert/strict";
const expected=await Bun.file(new URL("clipboard-private-lane-cases.json",import.meta.url)).json();
const machine=createMachine({initial:"empty",states:{empty:{on:{ADMIT:"queued"}},queued:{on:{ISSUE:"issued",CANCEL:"empty"}},issued:{on:{CANCEL:"empty",COMPLETE:{guard:({event})=>event.owner===1&&event.request===1,target:"empty"}}}}});
const actor=createActor(machine).start();
const send=(event)=>{const before=actor.getSnapshot().value;actor.send(event);return before!==actor.getSnapshot().value;};
send({type:"ADMIT"});
const actual={busy:send({type:"ADMIT"}),before_issue:send({type:"COMPLETE",owner:1,request:1})};
send({type:"ISSUE"});
actual.wrong_request=send({type:"COMPLETE",owner:1,request:2});actual.other_receiver=send({type:"COMPLETE",owner:2,request:1});
actual.accepted=send({type:"COMPLETE",owner:1,request:1});actual.replay=send({type:"COMPLETE",owner:1,request:1});
send({type:"ADMIT"});send({type:"ISSUE"});send({type:"CANCEL"});actual.cancelled_late=send({type:"COMPLETE",owner:1,request:1});
assert.deepEqual(actual,expected);console.log("XState agrees with seven private-lane outcomes");
