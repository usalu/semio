export const WALK_FARM_CHILD_ROLE_V1: "--semio-role=walk-farm-child";
export const WALK_FARM_CHILD_VARIABLE_V1: "SEMIO_WALK_FARM_CHILD";
export const WALK_FARM_CHILD_MODULES_V1: Readonly<Record<string,()=>Promise<{openDeriverV1:(root:string)=>unknown}>>>;
export function runCapturedWalkFarmChildV1(environment?: Readonly<Record<string,string|undefined>>): Promise<void>;
export function capturedWalkFarmLaunchV1(launch:{command:string;arguments:readonly string[];environment:Readonly<Record<string,string>>;implementation:string;text:()=>string},options:{root:string;moduleName?:string}):{readonly command:string;readonly arguments:readonly string[];readonly environment:Readonly<Record<string,string>>;cleanup():void};
