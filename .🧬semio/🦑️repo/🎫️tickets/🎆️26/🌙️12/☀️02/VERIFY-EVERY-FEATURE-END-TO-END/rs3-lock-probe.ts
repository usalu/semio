import { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { acquirePhysicalFileLocksV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
await receiveOrOpenScriptProcessInvocationV1(process.env, "retired-rs3:probe", async original => {
 const control=createIssuedResourceControlV1(original,"retired-rs3:probe",10000);
 const locks=await acquirePhysicalFileLocksV1(["C:/t/rs3/debug/.cargo-lock","C:/t/rs3/debug/.cargo-build-lock","C:/t/rs3/debug/.cargo-artifact-lock"],control,{version:1,wait:false});
 try { locks.check(); console.log("Acquired all three existing Cargo profile locks"); } finally { locks.close(); }
});


