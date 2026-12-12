import {resolveVitePackageV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts";
import {rewritePreview2ShimImports} from "../🟦️.ts";
export async function runCapturedBuildSourceV1(_args:readonly string[],proof:{recheck:()=>void}){proof.recheck();if(typeof rewritePreview2ShimImports!=="function")throw Error("Materializer entry unavailable");console.log(JSON.stringify({kind:"captured-existing-ready",vite:resolveVitePackageV1(process.cwd())}));}
