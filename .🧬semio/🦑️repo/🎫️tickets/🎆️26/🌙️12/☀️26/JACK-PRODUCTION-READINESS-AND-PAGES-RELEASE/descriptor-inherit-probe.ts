import assert from "node:assert/strict";
const env={...process.env};delete env.SEMIO_RUN_ID;delete env.SEMIO_RUN_DIRECTORY;const child=Bun.spawn(["repo","tools","exec","--light","bun","--","-e","console.log(\"inherited-probe\")"],{env,stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0);
