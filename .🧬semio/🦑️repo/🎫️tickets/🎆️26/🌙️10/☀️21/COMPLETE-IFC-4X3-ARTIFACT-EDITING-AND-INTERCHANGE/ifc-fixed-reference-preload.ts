/** 🧰 Loads the guarded fixed-reference candidate without modifying owners. */
import {dirname,resolve} from "node:path";import {fixedReferenceUpdates} from "./ifc-fixed-reference-overlay.ts";
const sources=fixedReferenceUpdates();Bun.plugin({name:"fixed-reference",setup(b){b.onLoad({filter:/(?:geometry|sectioned-solid|gradient-path)[.]ts$/},({path})=>{const contents=sources.get(resolve(path));if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};});}});
