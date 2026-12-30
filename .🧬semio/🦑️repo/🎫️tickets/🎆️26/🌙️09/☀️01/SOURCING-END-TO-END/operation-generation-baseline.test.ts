import { test, expect } from "bun:test";
import { OperationCompletionRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/operation-completions.ts";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import fixture from "./operation-generation-transition.json";
test("current actor does not match a terminal after the Store increments generation",()=>{
 const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:7},child={}, registry=new OperationCompletionRegistry();
 registry.started(child,owner,{operationId:fixture.operation,generation:fixture.before});
 expect(registry.observe(child,{receiver:0,operation:BigInt(fixture.operation),generation:BigInt(fixture.after),sequence:1,attempt:1},{})).toBe(false);registry.close();
});
