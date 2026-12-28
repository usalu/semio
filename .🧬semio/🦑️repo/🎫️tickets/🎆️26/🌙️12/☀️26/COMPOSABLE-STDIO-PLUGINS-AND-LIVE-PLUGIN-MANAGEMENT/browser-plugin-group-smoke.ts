import assert from "node:assert/strict";
import { proveMountedReactPluginGroupsV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/react.ts";
if(process.argv.includes("--help")){console.log("repo <this-script> <local React Play URL> [--browser-executable <path>] --language=en");process.exit(0);}
const endpoint=process.argv.find(value=>/^https?:[/][/]/.test(value)),index=process.argv.indexOf("--browser-executable"),executablePath=index>=0?process.argv[index+1]:undefined;
assert(index<0||(executablePath&&!executablePath.startsWith("--")),"--browser-executable requires a path");assert(endpoint,"A local managed React playground URL is required");
await proveMountedReactPluginGroupsV1(new URL(endpoint),{executablePath});
