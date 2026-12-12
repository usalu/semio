await new Promise<void>(resolve=>setTimeout(resolve,1));
const noop=()=>{};
export const provider={observeSource:noop,observeInput:(path:string)=>{(globalThis as any).__cargoProviderObserved=path;},observeOutput:noop,completeObservation:noop,prepareCapabilityLinks:()=>0,runCapabilityContributionChecks:()=>0,repositoryPackages:()=>[],workspaceForManifest:()=>({directory:".",manifest:"Cargo.toml",lock:"Cargo.lock",memberManifests:[]}),prepareInvocation:async()=>{}};
