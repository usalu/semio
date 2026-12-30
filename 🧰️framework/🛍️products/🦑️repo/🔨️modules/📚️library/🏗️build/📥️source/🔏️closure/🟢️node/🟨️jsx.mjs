import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1=schema.definitions.JsxCompiler.const;

/** 🏷️ The reserved capture key binding the TSX compiler independently of authored imports. */
export const SOURCE_CLOSURE_TSX_COMPILER_V1=SOURCE_CLOSURE_JSX_COMPILER_POLICY_V1.specifier;

/** 📦️ Reads only the two bounded files of the workspace's locked TypeScript installation. */
export function sourceClosureNodeReadCompilerImageV1(root,fs,join,policy){
 const directory=join(root,...policy.packagePath),path=join(directory,...policy.imagePath);
 const read=(name,maximum)=>{
  const fd=fs.openSync(name,fs.constants.O_RDONLY|(fs.constants.O_NOFOLLOW??0));
  try{
   const stat=fs.fstatSync(fd);
   if(!stat.isFile()||stat.size<1||stat.size>maximum)throw Error("Bounded TypeScript compiler image required");
   const bytes=Buffer.allocUnsafe(stat.size);
   for(let offset=0;offset<bytes.length;){const count=fs.readSync(fd,bytes,offset,bytes.length-offset,null);if(!count)throw Error("TypeScript compiler image shortened");offset+=count;}
   if(fs.fstatSync(fd).size!==stat.size)throw Error("TypeScript compiler image changed");
   return bytes;
  }finally{fs.closeSync(fd);}
 };
 return {path,manifest:read(join(directory,"package.json"),policy.maximumManifestBytes).toString("utf8"),bytes:read(path,policy.maximumImageBytes)};
}


/** 🔏️ Binds the installed compiler version to the exact compiler image bytes. */
export function sourceClosureNodeCompilerMarkerV1(version,bytes){
 if(typeof version!=="string"||!/^[0-9]+\.[0-9]+\.[0-9]+$/u.test(version))throw Error("Pinned TypeScript compiler version required");
 return `installed:typescript@${version}+${createHash("sha256").update(bytes).digest("base64url")}`;
}

/** 🔒️ Admits and evaluates only the digest-bound compiler image, with imports limited to builtins. */
export function sourceClosureNodeAdmitCompilerV1(image,services){
 const version=JSON.parse(image.manifest).version;
 if(typeof version!=="string"||!/^[0-9]+\.[0-9]+\.[0-9]+$/u.test(version))throw Error("Pinned TypeScript compiler version required");
 const marker=`installed:typescript@${version}+${services.createHash("sha256").update(image.bytes).digest("base64url")}`;
 if(marker!==image.marker)throw Error("Captured TypeScript compiler identity differs");
 const module={exports:{}},require=name=>{const builtin=services.getBuiltinModule(name);if(!builtin)throw Error("Only builtin compiler imports are permitted");return builtin;};
 const body=services.runInThisContext(`(function(exports,require,module,__filename,__dirname){\n${image.bytes.toString("utf8")}\n})`,{filename:image.path});
 body(module.exports,require,module,image.path,services.dirname(image.path));
 if(module.exports.version!==version||typeof module.exports.transpileModule!=="function")throw Error("Captured TypeScript compiler version differs");
 return module.exports;
}

/** 🪡️ Transforms TSX with the pinned compiler, refusing every error diagnostic before V8 sees its output. */
export function sourceClosureNodeJsxTextV1(path,text,compiler){
 if(!compiler||typeof compiler.transpileModule!=="function")throw Error("Admitted TSX compiler required");
 const result=compiler.transpileModule(text,{fileName:path,reportDiagnostics:true,compilerOptions:{jsx:compiler.JsxEmit.ReactJSX,module:compiler.ModuleKind.ESNext,target:compiler.ScriptTarget.ESNext,verbatimModuleSyntax:true}});
 const error=(result.diagnostics??[]).find(item=>item.category===compiler.DiagnosticCategory.Error);
 if(error)throw Error(`TS${error.code}: ${compiler.flattenDiagnosticMessageText(error.messageText,"\n")}`);
 return result.outputText;
}

/** 🔗️ Names static imports and reexports emitted by the TSX transform, including JSX pragmas. */
export function sourceClosureNodeJsxRuntimeImportsV1(path,text,compiler){
 const emitted=sourceClosureNodeJsxTextV1(path,text,compiler),source=compiler.createSourceFile(path+".js",emitted,compiler.ScriptTarget.ESNext,true,compiler.ScriptKind.JS),names=[];
 for(const statement of source.statements)if((compiler.isImportDeclaration(statement)||compiler.isExportDeclaration(statement))&&statement.moduleSpecifier&&compiler.isStringLiteral(statement.moduleSpecifier))names.push(statement.moduleSpecifier.text);
 return [...new Set(names)];
}
