import ts from "typescript";
import {probe} from "./captured-other.ts";
export async function runCapturedBuildSourceV1():Promise<void>{if(!ts.version)throw Error("Installed TypeScript required");await probe();}
