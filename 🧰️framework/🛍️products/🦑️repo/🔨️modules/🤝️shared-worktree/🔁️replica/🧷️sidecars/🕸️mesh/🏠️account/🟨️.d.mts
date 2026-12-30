export function accountHomeV1(platform?:NodeJS.Platform):string|undefined;
export function changesServiceV1(command:string,args:readonly string[]):boolean;
export function foreignServiceRefusalV1(command:string,args:readonly string[],home:string,ports?:Readonly<{account?:string|undefined;temporary?:string|null;path?:string}>):string|undefined;
