/** 📐️ The declared place and bounds of the locked TypeScript installation (`JsxCompiler` of the closure schema). */
export type SourceClosureJsxCompilerPolicyV1=Readonly<{specifier:string;packagePath:readonly string[];imagePath:readonly string[];maximumManifestBytes:number;maximumImageBytes:number}>;

/** 🧊️ The two bounded files of the installed compiler, read once. */
export type SourceClosureNodeCompilerImageV1=Readonly<{path:string;manifest:string;bytes:Buffer}>;

/** 🪪️ An admitted compiler, opaque to every caller: only the functions of this module look inside. */
export type SourceClosureNodeCompilerV1=Readonly<{version:string;transpileModule:Function}>;

/** 🔢️ The declared numbers of the JSX compiler. */
export declare const SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1:SourceClosureJsxCompilerPolicyV1;

/** 🏷️ The reserved capture key binding the TSX compiler independently of authored imports. */
export declare const SOURCE_CLOSURE_TSX_COMPILER_V1:string;

/** 📦️ Reads only the two bounded files of the workspace's locked TypeScript installation. */
export declare function sourceClosureNodeReadCompilerImageV1(root:string,fs:Pick<typeof import("node:fs"),"constants"|"openSync"|"fstatSync"|"readSync"|"closeSync">,join:(...parts:string[])=>string,policy:SourceClosureJsxCompilerPolicyV1):SourceClosureNodeCompilerImageV1;

/** 🔏️ Binds the installed compiler version to the exact compiler image bytes. */
export declare function sourceClosureNodeCompilerMarkerV1(version:unknown,bytes:Uint8Array):string;

/** 🔒️ Admits and evaluates only the digest-bound compiler image, with imports limited to builtins. */
export declare function sourceClosureNodeAdmitCompilerV1(image:SourceClosureNodeCompilerImageV1&Readonly<{marker:string}>,services:Readonly<{createHash:typeof import("node:crypto").createHash;runInThisContext:(code:string,options:Readonly<{filename:string}>)=>unknown;getBuiltinModule:(name:string)=>unknown;dirname:(path:string)=>string}>):SourceClosureNodeCompilerV1;

/** 🪡️ Transforms TSX with the pinned compiler, refusing every error diagnostic before V8 sees its output. */
export declare function sourceClosureNodeJsxTextV1(path:string,text:string,compiler:SourceClosureNodeCompilerV1):string;

/** 🔗️ Names static imports and reexports emitted by the TSX transform, including JSX pragmas. */
export declare function sourceClosureNodeJsxRuntimeImportsV1(path:string,text:string,compiler:SourceClosureNodeCompilerV1):string[];
