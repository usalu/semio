/** \u{1f9f0} Loads the ticket-only fixed-station candidate. */
import {dirname,resolve} from "node:path";import {fixedStationUpdates} from "./ifc-fixed-station-overlay.ts";
const sources=fixedStationUpdates();Bun.plugin({name:"fixed-station",setup(b){b.onLoad({filter:/(?:section-station-edit|source-edits)[.]ts$/},({path})=>{const contents=sources.get(resolve(path));if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};});}});
