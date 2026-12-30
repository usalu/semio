const replacements = [
  [
    "admitCargoSelectionV1, thinAdmittedCargoSelectionV1, type AdmittedCargoSourceRosterV1,",
    "admitCargoSelectionV1, thinAdmittedCargoSelectionV1, requireAdmittedCargoSelectionV1, type AdmittedCargoSelectionV1, type AdmittedCargoSourceRosterV1,"
  ],
  [
    "import { join, resolve,relative,isAbsolute,dirname } from \"node:path\";",
    "import { join, resolve,relative,isAbsolute,dirname,sep } from \"node:path\";"
  ],
  [
    "/** 🔨️`wasm-pack build` for `--target web`, restores `pkg/package.json`, verifies wasm output. */",
    "/** 📍️ Identifies the physical Cargo selection while its issued writer control is live. */\nfunction wasmPackageOriginV1(sources:AdmittedCargoSourceRosterV1,workspace:string,componentDir:string,control:CompilerAdmissionControl):WasmPackageOriginV1 {\n const cwd=resolve(componentDir),manifest=join(cwd,\"Cargo.toml\");\n requireAdmittedCargoSelectionV1(sources as AdmittedCargoSelectionV1,cwd,manifest,control);\n const workspaceRoot=realpathSync(workspace),physicalCwd=realpathSync(cwd),physicalManifest=realpathSync(manifest),tail=relative(workspaceRoot,physicalCwd);\n if(tail===\"..\"||tail.startsWith(\"..\"+sep)||isAbsolute(tail)||physicalManifest!==join(physicalCwd,\"Cargo.toml\"))throw Error(\"Exact contained WASM source origin required\");\n return Object.freeze({workspaceRoot,cwd:physicalCwd,manifest:physicalManifest});\n}\n/** 🔨️`wasm-pack build` for `--target web`, restores `pkg/package.json`, verifies wasm output. */"
  ],
  [
    "const sources=await port.admit(actual.arguments,{cwd:componentDir,environment,policy,storage:opts.storage,control});",
    "const sources=await port.admit(actual.arguments,{cwd:componentDir,environment,policy,storage:opts.storage,control});\n     const origin=wasmPackageOriginV1(sources,policy.workspaceRoot,componentDir,control);"
  ],
  [
    "return {files,owner:readWasmPackageOwnerV1(JSON.parse(readFileSync(join(pkgDir,\"package.json\"),\"utf8\")).semioWasmOwner),sz,provenance:",
    "return {files,origin,owner:readWasmPackageOwnerV1(JSON.parse(readFileSync(join(pkgDir,\"package.json\"),\"utf8\")).semioWasmOwner),sz,provenance:"
  ],
  [
    "return {files,owner:readWasmPackageOwnerV1({version:1,sourceOwner:policy.sourceOwner,mode:policy.mode}),sz,provenance};",
    "return {files,origin,owner:readWasmPackageOwnerV1({version:1,sourceOwner:policy.sourceOwner,mode:policy.mode}),sz,provenance};"
  ],
  [
    "()=>undefined,produced.provenance);",
    "()=>undefined,produced.provenance,produced.origin);"
  ],
  [
    "export interface ProducedWasmPackageViewV1{readonly files:",
    "export type WasmPackageOriginV1=Readonly<{workspaceRoot:string;cwd:string;manifest:string}>;\nexport interface ProducedWasmPackageViewV1{readonly origin:WasmPackageOriginV1;readonly files:"
  ],
  [
    "compilerStopped:()=>void,sources:CargoSourceProvenanceV1):Promise<void>{",
    "compilerStopped:()=>void,sources:CargoSourceProvenanceV1,origin:WasmPackageOriginV1):Promise<void>{"
  ],
  [
    "owner:Object.freeze({...owner}),sources,control:options.control,recheck",
    "owner:Object.freeze({...owner}),sources,origin,control:options.control,recheck"
  ]
];
export function transform(source){for(const [before,after] of replacements){if(source.split(before).length!==2)throw Error("anchor mismatch: "+before.slice(0,100));source=source.replace(before,after);}return source;}
