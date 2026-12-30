import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/📸️managed.json" with {type:"json"};

type Selection=Readonly<{version:1;engines:readonly string[];sourceDigest:string}>;

/** 🧭️ Admits only the exact root browser-tools managed engine request. */
export function managedBrowserToolsSelectionV1(argv:readonly string[]):Selection|undefined{
 if(argv[0]!=="repo"||argv[1]!=="dev"||argv[2]!=="browser-tools")return;
 const args=argv.slice(3),flag=args.at(-1),prefix="--component-source=";
 if(!flag?.startsWith(prefix))return;
 const value={version:1 as const,engines:args.slice(0,-1),sourceDigest:flag.slice(prefix.length)};
 if(validateJsonSchemaSubset(schema,value).length)return;
 return Object.freeze({...value,engines:Object.freeze(value.engines)});
}

