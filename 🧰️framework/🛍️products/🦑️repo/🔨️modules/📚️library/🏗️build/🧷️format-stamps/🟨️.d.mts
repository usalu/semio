export type FormatStampRowV1=Readonly<{id:string;own:string;live:string}>;
export type FormatStampEntryV1=Readonly<{id:string;schema:string;pointer:string;member?:string}>;
export type FormatStampTableV1=Readonly<{exitCode:number;danglingStore:Readonly<{code:string;exitCode:number}>;maximumReexecutions:number;progressMilliseconds:number;loadFailure:Readonly<{names:readonly string[];syntaxErrorPrefix:string;ownerCodes:readonly string[];unsettledPrefix:string;importMissing:Readonly<{pattern:string;suffixes:readonly string[]}>;backoffMs:readonly number[]}>;editFailure:Readonly<{backoffMs:readonly number[]}>;restartFailure:Readonly<{backoffMs:readonly number[]}>;reexecutionEnvironment:string;movedLiveEnvironment:string;movedSinceEnvironment:string;movedPatienceMilliseconds:number;movedProgressMilliseconds:number;movedFollowMaximum:number;movedFollowedEnvironment:string;admissionGuardRegistry:string;maximumSchemaBytes:number;readAttempts:number;readRetryMilliseconds:number;settleMilliseconds:number;maximumReportedStamps:number;languages:readonly string[];stamps:readonly FormatStampEntryV1[];resources:readonly Readonly<{prefix:string;stamps:readonly string[]}>[];texts:Readonly<Record<string,Readonly<Record<string,string>>>>}>;
export type FormatStampAdmissionV1=Readonly<{directory?:string;resource:string;mode:"shared"|"exclusive";phase?:"admitted"|"waiting"}>;
export type FormatStampKindV1="yield"|"refuse";
export interface FormatStampsV1{declare(id:string,document:unknown):void;owned():Map<string,unknown>;live(id:string):unknown;moved(ids:Iterable<string>):FormatStampRowV1[];ensureCurrent(ids?:Iterable<string>,context?:string,kind?:FormatStampKindV1):void;idsOf(resource:string):string[];guard(admission:FormatStampAdmissionV1):void}
export function formatStampProtocolV1():FormatStampTableV1;
export function formatStampLanguagesV1(environment?:Readonly<Record<string,string|undefined>>):string[];
export function formatStampTextV1(language:string,key:string,values?:Readonly<Record<string,string|number>>):string;
export function renderStaleImplementationV1(languages:readonly string[],moved:readonly FormatStampRowV1[],context?:string,kind?:FormatStampKindV1):string;
export class StaleImplementationErrorV1 extends Error{constructor(moved:readonly FormatStampRowV1[],options?:{context?:string;kind?:FormatStampKindV1;languages?:readonly string[]});readonly code:"SEMIO_STALE_IMPLEMENTATION";readonly moved:readonly FormatStampRowV1[];readonly context:string;readonly kind:FormatStampKindV1}
export function createFormatStampsV1(options?:{base:string;table?:FormatStampTableV1;environment?:Readonly<Record<string,string|undefined>>;read?:(path:string)=>unknown}):FormatStampsV1;
export function registerFormatStampGuardV1(registry:Pick<FormatStampsV1,"guard">,target?:object):()=>boolean;
export function isHalfEditedModuleLoadV1(error:unknown):boolean;
export function staleImplementationOfV1(error:unknown,environment?:Readonly<Record<string,string|undefined>>):{origin:"error"|"load"|"exit"|"edit";moved:readonly FormatStampRowV1[];message:string;path?:string;dependencyReadmission?:true;edit?:Readonly<{reason:string;path:string;rank:number}>}|undefined;
export function danglingDependencyStoreOfV1(error:unknown,options?:{lstat?:(path:string)=>{isSymbolicLink():boolean};exists?:(path:string)=>boolean;readlink?:(path:string)=>string;cwd?:()=>string}):Readonly<{package:string;link:string;target:string}>|undefined;
export class DanglingDependencyStoreErrorV1 extends Error{constructor(facts:Readonly<{package:string;link:string;target:string}>,languages:readonly string[],cause?:unknown);readonly code:string;readonly package:string;readonly link:string;readonly target:string}
export function renderEditRestartV1(languages:readonly string[],edit:Readonly<{reason:string;path:string}>,values:Readonly<Record<string,string|number>>,diagnostic?:unknown):string;
export function exitIfStaleImplementationV1(error:unknown,options?:{write?:(text:string)=>void;exit?:(code:number)=>never|void;sleepSync?:(milliseconds:number)=>void;environment?:Readonly<Record<string,string|undefined>>}):void;
export const formatStampsV1:FormatStampsV1;
export function declareFormatStampV1(id:string,document:unknown):void;
export function requireCurrentFormatStampsV1(ids?:Iterable<string>,context?:string,kind?:FormatStampKindV1):void;
