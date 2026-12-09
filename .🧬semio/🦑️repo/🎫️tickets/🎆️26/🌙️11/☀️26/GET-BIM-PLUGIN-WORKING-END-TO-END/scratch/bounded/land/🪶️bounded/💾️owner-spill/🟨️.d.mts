/** 💾 An append-only segment of finished owners, one checksummed record per owner. */
export interface OwnerSpillV1{spill(name:string,value:unknown):void;take(name:string):unknown;has(name:string):boolean;names():string[];readonly size:number;residentBytes():number;segmentBytes():number;[member:string]:unknown;}
export function openOwnerSpillV1(options:{file:string}):OwnerSpillV1;
