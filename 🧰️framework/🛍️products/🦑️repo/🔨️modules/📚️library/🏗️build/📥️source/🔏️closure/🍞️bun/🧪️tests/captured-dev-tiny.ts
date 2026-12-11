declare global{interface ImportMeta{readonly semioCapturedImplementationIdentity?:string;readonly semioCapturedLoaderIdentity?:string;readonly semioCapturedPhysicalSources?:unknown}}
export async function runCapturedBuildSourceV1(_args:readonly string[],proof:{sha256:string;loaderSha256:string;root:string}):Promise<void>{
 const sources=import.meta.semioCapturedPhysicalSources as {root:string;sources:readonly {path:string}[]}|undefined;
 if(import.meta.semioCapturedImplementationIdentity!==proof.sha256||import.meta.semioCapturedLoaderIdentity!==proof.loaderSha256||sources?.root!==proof.root||!sources.sources.some(row=>row.path.endsWith("captured-dev-tiny.ts")))throw Error("Actual captured Source authority required");
}
