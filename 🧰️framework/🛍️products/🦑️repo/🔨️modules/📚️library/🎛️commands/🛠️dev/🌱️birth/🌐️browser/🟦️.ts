import type { NativeBuildCallerCapabilitiesV1 } from "../../../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { readBuildMode } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { browserDescribeArgumentsV1 } from "../../🌐️browser-describe/🟦️.ts";
import toolsSchema from "../../🌐️browser-tools/🧬️schema/🔣️.json" with {type:"json"};
import {nativeBrowserSiteSelectionV1} from "../../🌐️browser-site/🧭️selection/🟦️.ts";

/** 🌐️ Selects the declared browser profile for an exact valid producer request. */
export function rootDevBrowserModeV1(argv:readonly string[],environment:NodeJS.ProcessEnv):"prototype"|"release"|null{
 if(argv[0]!=="dev")return null;
 const route=argv[1],variant=argv[2],hasVariant=typeof variant==="string"&&/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(variant);
 let mode:string|undefined;
 if(route==="browser-describe"){browserDescribeArgumentsV1(argv.slice(2));mode="release";}
 else if(route==="browser-tools"){if(validateJsonSchemaSubset(toolsSchema,argv.slice(2)).length)throw Error("Invalid browser tools selection");mode=environment.SEMIO_BUILD_MODE??"prototype";}
 else if(route==="browser-assets")mode=argv.length===3?argv[2]:undefined;
 else if(route==="browser-build")mode=argv.length===4&&hasVariant?argv[3]:undefined;
 else if(route==="browser-pack")mode=argv.length===5&&hasVariant&&argv[3]!==""&&argv[4]!==""?"release":undefined;
 else if(route==="browser-site")mode=nativeBrowserSiteSelectionV1(["repo",...argv])?"release":undefined;
 else return null;
 if(mode!=="prototype"&&mode!=="release")throw Error("Invalid browser request profile");
 if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==mode)throw Error("Browser request profile disagrees with the requested build mode");
 return readBuildMode(mode);
}

/** 🌐️ Issues native authority for exact graph-independent browser producer requests. */
export async function rootDevBrowserFreshCapabilitiesV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv):Promise<NativeBuildCallerCapabilitiesV1|null>{
  const profile=rootDevBrowserModeV1(argv,environment);
  if(profile===null)return null;
  const [{createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1},{parseBuildInvocationV1}]=await Promise.all([
    import("../../../../🏗️build/📥️caller/🟦️.ts"),import("../../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const effective={...environment,SEMIO_BUILD_MODE:profile},{tool}=parseBuildInvocationV1([],effective);
  const original=environment.SEMIO_SCRIPT_CAPABILITIES===undefined?createNativeBuildCallerCapabilitiesV1(root,argv,tool,effective):readBuildAuthoringCapabilitiesV1(root,argv,tool,JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES),effective);
  if(original.buildMode!==profile)throw Error("Browser request profile disagrees with the Original build mode");
  return original;
}
