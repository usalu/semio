/** 🗄️ The source analysis store of the workspace dataset, or none while the workspace has no data directory. */
export const workspaceAnalysisStoreDirectoryV1:(workspaceRoot:string,closureStore?:(workspaceRoot:string)=>string|undefined)=>string|undefined;
export function useWorkspaceAnalysisStoreV1(workspaceRoot:string,environment?:Readonly<Record<string,string|undefined>>,closureStore?:(workspaceRoot:string)=>string|undefined):void;
