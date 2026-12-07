import{findBuildDoorRootV1}from"../../🟦️.ts";
import{runBuildDoorMainV1}from"../../🏃️main/🟦️.ts";

/** 🏃️ Runs the front door's main exactly as the sealed snapshot runs it (`🏛️sealed/🚪️entry`), without the trampoline and without a store: the law files of the door spawn it to observe the door's own output, language, refusals and module budget; the trampoline and the store have their own laws. */
await runBuildDoorMainV1(findBuildDoorRootV1(import.meta.dirname),process.argv.slice(2),process.env);
