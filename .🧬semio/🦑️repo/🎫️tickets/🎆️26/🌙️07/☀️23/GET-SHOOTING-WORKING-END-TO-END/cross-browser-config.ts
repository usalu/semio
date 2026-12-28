import {basename} from "node:path";
export type BrowserEngineV1 = "chromium" | "firefox" | "webkit";
export function browserLaunchV1(engine:string):{headless:true;args:string[];channel?:"chromium"} {
 if(engine==="chromium")return {headless:true,args:["--enable-unsafe-swiftshader"],channel:"chromium"};
 if(engine==="firefox"||engine==="webkit")return {headless:true,args:[]};
 throw Error("Expected chromium, firefox, or webkit");
}
export function modelStemV1(file:string):string{return basename(file).replace(/\.glb$/i,"")}
