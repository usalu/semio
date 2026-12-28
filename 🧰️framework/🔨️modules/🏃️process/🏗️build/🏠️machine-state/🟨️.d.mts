export function machineStateDirectoryV1(environment?:Readonly<Record<string,string|undefined>>):string|undefined;
export function machinePathV1(root:string,...segments:string[]):string;
export function machineNamedRootV1(root:string,environment?:Readonly<Record<string,string|undefined>>):boolean|undefined;
