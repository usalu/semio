export function liveStateDirectoriesV1(checkouts:readonly string[],environment?:Record<string,string|undefined>):[part:string,directory:string][];
export function liveStoreRootsV1(checkouts:readonly string[],environment?:Record<string,string|undefined>):string[];
export function accountHomeV1(platform?:string):string;
export function homeRootsV1(home:string):string[];
export function productProgramV1(program:string|undefined,checkouts:readonly string[]):boolean;
export function installLiveStateGuardV1(directories:readonly (readonly [part:string,directory:string])[],stores?:readonly string[],checkouts?:readonly string[],account?:()=>string,own?:readonly string[]):void;
export function guardLiveStateV1(checkouts:readonly string[],environment?:Record<string,string|undefined>,ports?:Readonly<{account?:()=>string;own?:readonly string[]}>):void;
