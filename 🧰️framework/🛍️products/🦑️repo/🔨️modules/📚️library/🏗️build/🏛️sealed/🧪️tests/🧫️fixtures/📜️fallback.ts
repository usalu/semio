/** 📜️ Fixture for build sealed: a front door script whose live start code does not link (`FIXTURE_BROKEN` names the module that fails), so it must run the stored generation. */
import{findSealedRootV1}from"../../🟦️.ts";
import{runStoredGenerationV1}from"../../🚦️trampoline/🛟️fallback/🟨️.mjs";
import{fixtureEntryV1,testPolicyV1}from"./🟦️.ts";

const root=findSealedRootV1(process.env.FIXTURE_ROOT!);
try{await import(process.env.FIXTURE_BROKEN!);process.exitCode=99;}
catch(error){process.exitCode=await runStoredGenerationV1({root,argv:process.argv.slice(2),environment:process.env,error,doorEntry:fixtureEntryV1,cacheDirectory:testPolicyV1.cacheDirectory});}
