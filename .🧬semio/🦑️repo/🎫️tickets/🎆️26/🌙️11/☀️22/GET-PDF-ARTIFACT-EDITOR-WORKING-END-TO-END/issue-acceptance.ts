import {createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1} from "@semio-tech/repo-lib/build";
import {resolve} from "node:path";
import {pdfNativeCargoRequestsV1} from "./native-cargo-requests.ts";

/** 🎟️ Authors the exact PDF acceptance exec and its three finite project descendants before Repo issues its original envelope. */
const root=resolve(process.cwd()),script=resolve(import.meta.dir,"acceptance.ts"),args=["exec","--projects=os-hub","--","repo",script,"gates","e2e"],environment={...process.env,SEMIO_BUILD_MODE:"prototype",SEMIO_LANGUAGE:"en"},base=createNativeBuildCallerCapabilitiesV1(root,args,"semio",environment),launches=[...base.launches,...["check","build","test"].map(target=>["repo","run",`@semio-tech/stdio-pdf:${target}`]),...pdfNativeCargoRequestsV1.map(words=>["repo",...words])],authored={...base,launches};
readBuildAuthoringCapabilitiesV1(root,args,"semio",authored,environment);
const child=Bun.spawn(["repo","--tool=semio","--workers=off","--language=en",...args],{cwd:root,env:{...environment,SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(authored)},stdin:"inherit",stdout:"inherit",stderr:"inherit"});
process.exitCode=await child.exited;
