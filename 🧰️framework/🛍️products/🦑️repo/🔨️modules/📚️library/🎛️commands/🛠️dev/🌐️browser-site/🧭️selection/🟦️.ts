import { browserDescribeArgumentsV1 } from "../../🌐️browser-describe/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type BrowserSiteMetadataV1 = "hub" | "framework" | "workspace";

/** 🧭️ Admits one release site and retains its exact component source selection. */
export function nativeBrowserSiteSelectionV1(argv: readonly string[]): Readonly<{version:1;variant:string;placement:"registered"|"repository";componentSource?:string;dependencyMetadata?:BrowserSiteMetadataV1}> | undefined {
 const [executable,command,target,variant,mode,...options]=argv;
 if(executable!=="repo"||command!=="dev"||target!=="browser-site"||!variant||mode!=="release")return undefined;
 let placement:"registered"|"repository"="registered",componentSource:string|undefined,dependencyMetadata:BrowserSiteMetadataV1|undefined;
 for(const option of options){
  if(option==="--compiler-placement=repository"&&placement==="registered")placement="repository";
  else if(option.startsWith("--component-source=")&&componentSource===undefined)componentSource=option.slice("--component-source=".length);
  else if (option.startsWith("--dependency-metadata=") && dependencyMetadata === undefined) {
   const value = option.slice("--dependency-metadata=".length);
   if (value !== "hub" && value !== "framework" && value !== "workspace") return undefined;
   dependencyMetadata = value;
  }
  else return undefined;
 }
 if (dependencyMetadata !== undefined && (placement !== "registered" || (dependencyMetadata === "hub") !== (componentSource !== undefined))) return undefined;
 const selected={version:1 as const,variant,placement,...componentSource===undefined?{}:{componentSource},...dependencyMetadata===undefined?{}:{dependencyMetadata}};
 try{browserDescribeArgumentsV1([variant,...placement==="repository"?["--compiler-placement=repository"]:[]]);if(validateJsonSchemaSubset(schema,selected).length)return undefined;return Object.freeze(selected);}catch{return undefined;}
}
