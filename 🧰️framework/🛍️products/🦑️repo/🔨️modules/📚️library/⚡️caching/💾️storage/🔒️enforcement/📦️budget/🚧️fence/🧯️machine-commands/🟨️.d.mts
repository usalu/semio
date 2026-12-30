export function shellCommandsV1(text:string,inherited?:ReadonlyMap<string,unknown>,depth?:number,params?:readonly string[]|null):string[][];
export function machineCommandRefusalV1(commands:readonly (readonly string[])[],context?:Readonly<{test?:string;environment?:Readonly<Record<string,string|undefined>>;cwd?:string;checkouts?:readonly string[];own?:readonly string[];run?:(program:string,args:readonly string[],options:unknown)=>{stdout?:string}}>):(Error&{code:string;command:string;test:string})|undefined;
export function startedCommandsV1(key:string,args:readonly unknown[]):string[][];
