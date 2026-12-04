export declare function collectCatalogueDataV1(root:string,port:Readonly<{
 exists:(path:string)=>Promise<boolean>;
 read:(path:string)=>Promise<Uint8Array>;
}>):Promise<void>;
