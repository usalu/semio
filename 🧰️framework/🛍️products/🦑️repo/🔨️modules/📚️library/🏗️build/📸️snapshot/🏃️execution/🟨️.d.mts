import type {BuildGraphV1} from "../../🕸️graph/📋️model/🟦️.ts";
export function projectSnapshotExecutionV1(graph:BuildGraphV1,roots:Readonly<{live:string;source:string}>|undefined):BuildGraphV1;
export function snapshotExecutionRootsV1(environment:NodeJS.ProcessEnv,root:string):Promise<Readonly<{live:string;source:string}>|undefined>;
