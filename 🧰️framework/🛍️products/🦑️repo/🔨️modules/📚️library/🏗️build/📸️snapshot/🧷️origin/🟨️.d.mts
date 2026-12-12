export type SnapshotViewV1=Readonly<{digest:string;liveRoot:string;snapshotRoot:string;receiptFile:string}>;
export function snapshotReceiptFileV1(root:string):string;
export function snapshotReceiptFileOfLaneV1(base:string,lane:string):string;
export function snapshotOriginOfRootV1(root:string,readFile?:(file:string)=>string):SnapshotViewV1|undefined;
export function snapshotRootOfEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,readFile?:(file:string)=>string):string|undefined;
export function snapshotViewBindingV1(view:SnapshotViewV1,environment?:Readonly<Record<string,string|undefined>>):Readonly<Record<string,string>>;
export function snapshotViewEnvironmentV1<Environment extends Readonly<Record<string,string|undefined>>>(view:SnapshotViewV1,environment:Environment):Environment&Readonly<Record<string,string>>;
export function snapshotHeldViewV1(receipt:Readonly<{digest:string;liveRoot:string;snapshotRoot:string;mode:string}>,base:string,lane:string,environment?:Readonly<Record<string,string|undefined>>,write?:(file:string,text:string)=>void):Readonly<{root:string;digest:string;environment:Readonly<Record<string,string>>}>;
export function snapshotAdoptOriginV1(root:string,environment?:Record<string,string|undefined>,readFile?:(file:string)=>string):SnapshotViewV1|undefined;
