/** 💤 Project nodes of finished owners spilled to a file until read. */
export interface LazyProjectsV1{release(projects:Record<string,unknown>,name:string):boolean;stats():{spilled:number;materialized:number;resident:number;segment:number};close():void;}
export function createLazyProjectsV1(options?:{directory?:string;remove?:boolean}):LazyProjectsV1;
