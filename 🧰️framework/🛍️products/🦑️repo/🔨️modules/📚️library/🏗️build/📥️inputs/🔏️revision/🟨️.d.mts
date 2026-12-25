/** 📏️ The declared ceilings of the source revision capture: the schema file beside the module is their single source. */
export const REVISION_POLICY_V1:Readonly<{maximumSourceBytes:number;maximumTextBytes:number;maximumChunkBytes:number;maximumPathUnits:number;maximumAncestors:number;settleMilliseconds:number;maximumSettledRevisions:number}>;
/** 🧾️ Copies a bounded ordinary Source observation without a descriptor, owner or effect port. */
export interface BoundedSourceRevisionV1{readonly sha256:string;readonly byteLength:number;readonly text:string|null}
/** 🔏️ Allows only reducing byte extents; retained UTF8 text also requires the private text ceiling. */
export function captureBoundedSourceRevisionV1(path:string,maximumBytes:number,retainText?:boolean):BoundedSourceRevisionV1;
/** 🖼️ The workspace root of the captured Source image this process runs from, when it runs from one. */
export function capturedPhysicalSourceRootV1():string|undefined;
/** 🔐️ Reads a workspace Source through its admitted image only when an alternate physical root holds the same revision. */
export function captureMatchingSourceRevisionV1(path:string,capturedPath:string,maximumBytes:number,retainText?:boolean):BoundedSourceRevisionV1;
/** 🧊️ Offers only the digest and bounded text of the actual held Source. */
export function bindCapturedPhysicalSourceV1(root:string):Readonly<{digest(path:string):string|undefined;text(path:string,maximumBytes:number):string|undefined}>|undefined;

/** 🧾️ Reads the bounded workspace project authority admitted to the command source image. */
export function captureWorkspaceProjectRevisionV1(root:string):BoundedSourceRevisionV1&Readonly<{text:string}>;

/** 📦️ Compiler-private immutable DATA binds original paths to captured bytes without granting custody. */
export interface CapturedPhysicalSourcesV1{readonly version:1;readonly root:string;readonly sources:readonly{readonly path:string;readonly sha256:string}[]}

/** 🖼️ Compiler-private captured byte lengths, plus the exact text of each data Source no module imports. */
export interface CapturedPhysicalSourceImagesV1{readonly version:1;readonly images:readonly{readonly path:string;readonly byteLength:number;readonly text?:string}[]}

/** 🧭️ The compiler substitutes this caller-owned field without changing ordinary artifact metadata. */
export interface PhysicalSourceModuleMetaV1{readonly semioPhysicalSourceURL?:string}
/** 🧭️ Selects only explicit physical Source provenance; the ordinary URL keeps execution identity. */
export function physicalSourceOriginV1(moduleURL:string,compiledSourceURL?:string):string;
/** 📄️ Returns reducing UTF8 contract DATA under actual physical descriptor and captured-byte checks. */
export function capturePhysicalSourceTextV1(url:URL,maximumBytes:number):string;
/** 🧍️ Declares that this process runs exactly one invocation, so module top levels evaluated outside the async context count as pinned while its pin is open. */
export function useProcessWideImplementationPinV1():void;
/** 📍️ True while an invocation is committed to the implementation it loaded, so no self-check refuses a Source edited since. */
export function implementationPinnedV1():boolean;
/** 📌️ Runs `body` committed to the implementation this process loaded; pins nest and a failing body releases its pin. */
export function withImplementationPinV1<T>(body:()=>Promise<T>|T):Promise<T>;
/** 📸️ Reads authority data once per pinned invocation and returns the first answer to every later read of the key. */
export function pinnedAuthorityReadV1<T>(key:string,read:()=>T):T;
export function settleAuthorityTextV1(key:string,text:string|undefined):void;
export function settledAuthorityTextV1(key:string):string|undefined;
/** 🧽️ Forgets the authority snapshot. */
export function clearPinnedAuthorityV1():void;
/** 👁️ Observes current physical revision DATA only for paths admitted to a captured image, retaining all descriptor and finite-byte guards. */
export function observeCurrentSourceRevisionV1(path:string,maximumBytes:number):BoundedSourceRevisionV1&Readonly<{text:null}>;
