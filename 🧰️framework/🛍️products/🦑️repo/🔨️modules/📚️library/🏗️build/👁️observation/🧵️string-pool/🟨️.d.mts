export type StringPoolV1={share<T>(text:T):T;readonly size:number;clear():void;stats():{entries:number;characters:number}};
export function createStringPoolV1(maximumCharacters:number):StringPoolV1;
