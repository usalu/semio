/** 🫀️ Contract: every cooperative yield point of the closure derivation counts one unit of work for the heartbeat of the graph custody, whether or not it publishes progress. */
import {expect,test} from "bun:test";
import {inferenceWorkV1} from "../../../../🫀️work-beat/🟨️.mjs";
import {yieldInferenceV1} from "../../🟨️.mjs";

test("a yield point without an invocation counts exactly one unit of work and a refused one counts too",async()=>{
 const before=inferenceWorkV1();
 await yieldInferenceV1({},"build:closure-graph",1);await yieldInferenceV1({},"build:closure-graph",2,true);
 expect(inferenceWorkV1()).toBe(before+2);
 const controller=new AbortController();controller.abort(Error("stop"));
 await expect(yieldInferenceV1({ownerSignal:controller.signal},"build:closure-graph",3)).rejects.toThrow("stop");
 expect(inferenceWorkV1()).toBe(before+3);
});
