import {pathToFileURL} from "node:url";
const root="/Users/ueli/.l/3f08/pool-0",entry="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🌿️environment/🧪️test-output/🟦️.ts";
try{await import(pathToFileURL(`${root}/${entry}`).href);console.log("import passed")}catch(error){console.error(error);if(error&&typeof error==="object"&&"errors" in error)console.error((error as {errors:unknown}).errors);process.exitCode=1;}
