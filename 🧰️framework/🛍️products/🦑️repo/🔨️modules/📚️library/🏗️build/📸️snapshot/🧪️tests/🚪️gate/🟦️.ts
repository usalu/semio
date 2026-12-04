import {pathToFileURL} from "node:url";

/** 🧪️ Runs an isolated test entry through the public checkout and script argument contract. */
export const snapshotTestRepoV1=[process.execPath,import.meta.filename] as const;

if(import.meta.main){
 const [entry,...args]=process.argv.slice(2),root=process.env.SEMIO_WORKSPACE_ROOT;
 if(!root||root!==process.env.REPO_ROOT||!entry)throw Error("Snapshot checkout and script required");
 process.env.SEMIO_TEST_SNAPSHOT_GATE=root;
 process.argv=[process.execPath,entry,...args];
 await import(pathToFileURL(entry).href);
}
