import{expect,test}from"bun:test";
import{CARGO_GRANT_POLICY_V1,cargoOffloadGrantV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import{offloadFleetGrantFactsV1}from"../🟦️.ts";

const variable=CARGO_GRANT_POLICY_V1.offload.fleetSlotsEnvironment;

/** 🛰️ Contract: the probe exports the free fleet slots only for a mode that sends ordinary units to the fleet and only when somebody has a free slot; whatever it exports, the Cargo grant reads back as the same slots. */
test("the probe exports free slots for distribute and pin, nothing for never, finals, no answer or no free slot",async()=>{
 const asks=(value:number|null)=>async()=>value;
 expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"distribute"},{},asks(105))).toEqual({[variable]:"105"});
 expect(await offloadFleetGrantFactsV1({},{},asks(7))).toEqual({[variable]:"7"});
 expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"pin:g1-m01"},{},asks(3))).toEqual({[variable]:"3"});
 for(const mode of["never","finals"])expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:mode},{},asks(105)),mode).toEqual({});
 expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"distribute"},{},asks(null))).toEqual({});
 expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"distribute"},{},asks(0))).toEqual({});
 expect(await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"distribute"},{},async()=>{throw new Error("scheduler down");})).toEqual({});
});

test("the exported slots are the slots the Cargo grant sizes its jobs from",async()=>{
 const facts=await offloadFleetGrantFactsV1({SEMIO_OFFLOAD:"distribute"},{},async()=>40);
 expect(cargoOffloadGrantV1(["check"],facts,10,514)?.jobs).toBe(50);
 expect(cargoOffloadGrantV1(["check"],{},10,514)).toBeUndefined();
});
