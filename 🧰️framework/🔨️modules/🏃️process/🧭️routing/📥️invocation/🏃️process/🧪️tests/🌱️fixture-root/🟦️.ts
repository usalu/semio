import{receiveScriptProcessRequestInvocationV1,SCRIPT_PROCESS_INVOCATION_ENV,type IssuedScriptInvocationV1,type ScriptProcessEnvelope}from"../../🟦️.ts";

/** 🌱️ Runs one fixture as its own root birth, detached from the ambient process envelope of the runner that hosts the scenario, exactly as a forwarded request becomes its own root; a fixture that opens its own envelope directly would be refused as a nested envelope that does not preserve its actual parent. */
export function withFixtureRootEnvelopeV1<T>(envelope:ScriptProcessEnvelope,run:(invocation:IssuedScriptInvocationV1)=>Promise<T>):Promise<T>{return receiveScriptProcessRequestInvocationV1({[SCRIPT_PROCESS_INVOCATION_ENV]:JSON.stringify(envelope)},run);}
