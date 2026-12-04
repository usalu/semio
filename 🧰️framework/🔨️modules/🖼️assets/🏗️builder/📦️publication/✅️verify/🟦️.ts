import {checkAssetArtifacts} from "../🟦️.ts";

try{checkAssetArtifacts();console.log("Asset owner verified current deterministic outputs");}
catch(error){console.error(error instanceof Error?error.message:String(error));process.exitCode=1;}
