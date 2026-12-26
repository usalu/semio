export type SharedModuleEdgesV1<Edge>=Readonly<{of(file:string,role:string):Promise<readonly Edge[]>;reads():number}>;
export function createSharedModuleEdgesV1<Edge>(read:(file:string,role:string)=>Promise<readonly Edge[]>):SharedModuleEdgesV1<Edge>;
