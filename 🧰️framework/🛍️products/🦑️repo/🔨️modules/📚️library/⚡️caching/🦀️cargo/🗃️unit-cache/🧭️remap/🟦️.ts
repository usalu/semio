import {copyFileSync,existsSync,linkSync,mkdirSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {randomBytes} from "node:crypto";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
import {checkoutSnapshotRootOfV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧭️place/🟦️.ts";

/** 🧭️ One `--remap-path-prefix=FROM=TO` of a compiler command line. */
export type RemapV1=Readonly<{from:string;to:string}>;

/** 🧭️ Every path remapping of a command line, in order (`--remap-path-prefix=F=T` and `--remap-path-prefix F=T`; the compiler splits at the last `=`). */
export function remapsOfV1(args:readonly string[]):readonly RemapV1[]{
 const rows:RemapV1[]=[];
 for(let index=0;index<args.length;index++){
  const argument=args[index]!,spec=argument==="--remap-path-prefix"?args[++index]??"":argument.startsWith("--remap-path-prefix=")?argument.slice("--remap-path-prefix=".length):undefined;
  if(spec===undefined)continue;
  const cut=spec.lastIndexOf("=");if(cut>0)rows.push({from:spec.slice(0,cut),to:spec.slice(cut+1)});
 }
 return rows;
}

const trimmed=(path:string):string=>path.length>1?path.replace(/\/+$/u,""):path;

/** 🧭️ The name the compiler records for `path`: the LAST remapping whose `from` is a whole-component prefix wins and is applied once (`to` joined with the rest, `to` alone when nothing is left); an uncovered path keeps its spelling. This is `FilePathMapping::map_prefix` of rustc; the test compares it with the compiler itself.
 * @see https://doc.rust-lang.org/rustc/command-line-arguments.html#--remap-path-prefix-remap-source-names-in-output */
export function remappedNameV1(remaps:readonly RemapV1[],path:string):string{
 for(let index=remaps.length-1;index>=0;index--){
  const from=trimmed(remaps[index]!.from),to=remaps[index]!.to;
  const rest=path===from?"":path.startsWith(from==="/"?"/":from+"/")?path.slice(from==="/"?1:from.length+1).replace(/^\/+/u,""):undefined;
  if(rest===undefined)continue;
  return rest===""?to:to===""?rest:trimmed(to)+"/"+rest;
 }
 return path;
}

/** 🧭️ Whether some remapping covers `path` at all. */
export const remappedV1=(remaps:readonly RemapV1[],path:string):boolean=>remappedNameV1(remaps,path)!==path||remaps.some(row=>row.from===path&&row.to===path);

const BUILD_DIRECTORY_NAME="/cargo/build-dir";
const OUT_DIRECTORY_NAME="/cargo/out-dir",WORKSPACE_DIRECTORY_NAME="/semio/workspace",LINKED_CRATE_TYPES:readonly string[]=["bin","proc-macro","cdylib","dylib"];
const MACHINE_ROOTS:readonly (readonly [RegExp,string])[]=[[/[\\/]registry[\\/]src$/u,"⟨cargo-registry-src⟩"],[/[\\/]git[\\/]checkouts$/u,"⟨cargo-git-checkouts⟩"],[/[\\/]lib[\\/]rustlib[\\/]src[\\/]rust$/u,"⟨rust-src⟩"]];

/** 🧭️ The same argument with the machine-specific `FROM` of a remapping replaced by the role it plays (the cargo registry source cache, the git checkouts, the compiler's source copy, and Cargo's build directory, which Cargo remaps to `/cargo/build-dir` from wherever the lane or the target directory lives). What such a remapping does to the recorded names is fixed by its `TO`; where the cache lives on the machine does not matter, so two machines with different homes give the same key. Other arguments and remappings of unknown roots are returned unchanged. */
export function machineNeutralRemapV1(argument:string):string{
 if(!argument.startsWith("--remap-path-prefix="))return argument;
 const spec=argument.slice("--remap-path-prefix=".length),cut=spec.lastIndexOf("=");if(cut<=0)return argument;
 const from=spec.slice(0,cut).replace(/[\\/]+$/u,"");
 if(spec.slice(cut+1)===BUILD_DIRECTORY_NAME)return"--remap-path-prefix=⟨cargo-build-dir⟩="+BUILD_DIRECTORY_NAME;
 if(spec.slice(cut+1)===OUT_DIRECTORY_NAME)return"--remap-path-prefix=⟨cargo-out-dir⟩="+OUT_DIRECTORY_NAME;
 if(spec.slice(cut+1)===WORKSPACE_DIRECTORY_NAME)return"--remap-path-prefix=⟨cargo-workspace⟩="+WORKSPACE_DIRECTORY_NAME;
 for(const [pattern,token] of MACHINE_ROOTS)if(pattern.test(from))return"--remap-path-prefix="+token+spec.slice(cut);
 return argument;
}

const argumentValues=(args:readonly string[],flag:string):string[]=>args.flatMap((argument,index)=>argument===flag?[args[index+1]??""]:argument.startsWith(flag+"=")?[argument.slice(flag.length+1)]:[]);
const codegenValue=(args:readonly string[],name:string):string|undefined=>args.flatMap((argument,index)=>argument==="-C"?[args[index+1]??""]:argument.startsWith("-C")&&argument.length>2?[argument.slice(2)]:[]).find(value=>value.startsWith(name+"="))?.slice(name.length+1);

/** 🍎️ Whether the unit links for macOS: Apple's linker options belong to the Mach-O link only, so a unit cross-compiled to another target (a wasm component linked by `wasm-component-ld` on a macOS host) gets none of them. Cargo gives no `--target` to the host's own units (proc-macros, build scripts). */
export const appleLinkV1=(args:readonly string[]):boolean=>{const target=argumentValues(args,"--target")[0];return target===undefined||/-apple-/u.test(target);};

/** 🧷️ The linker flag that gives a proc-macro, cdylib or dylib library the same install name wherever it is linked: the output path (a lane directory, a worker's work directory) would otherwise be inside the linked bytes. The library is loaded by path (by the compiler, a plugin host or `dlopen`), so the name is never used to find it. `[]` off macOS and for every other crate type. */
export function installNameArgumentsV1(args:readonly string[],platform:NodeJS.Platform=process.platform):readonly string[]{
 if(platform!=="darwin"||!appleLinkV1(args)||args.some(argument=>argument.includes("install_name"))||!argumentValues(args,"--crate-type").some(type=>type==="proc-macro"||type==="cdylib"||type==="dylib"))return[];
 const name=argumentValues(args,"--crate-name")[0];
 return name===undefined?[]:["-Clink-arg=-Wl,-install_name,@rpath/lib"+name+(codegenValue(args,"extra-filename")??"")+".dylib"];
}

/** 🧷️ The flag that makes a Mach-O output independent of the directory it was linked in: the debug map of the linked file names every object file by its absolute path, so two links of the same unit in different directories differ in those bytes. Rooting the object names at the output directory (which holds them) leaves `name.o` in both a local and a worker link. Given for the units that link for macOS (proc-macro, bin, dylib, cdylib), never for another target and never when the command line already says so. */
export function objectRootArgumentsV1(args:readonly string[],outDir:string,platform:NodeJS.Platform=process.platform):readonly string[]{
 if(platform!=="darwin"||!appleLinkV1(args)||args.some(argument=>argument.includes("oso_prefix")))return[];
 return argumentValues(args,"--crate-type").some(type=>["bin","proc-macro","dylib","cdylib"].includes(type))?["-Clink-arg=-Wl,-oso_prefix,"+outDir.replace(/\/+$/u,"")+"/"]:[];
}

/** 🦀️ The remap that keeps the standard library's source out of a unit: with the `rust-src` component installed rustc names the code of `core` that it inlines by its real path below the sysroot (`<sysroot>/lib/rustlib/src/rust/library/...`) in the debug information of the unit, without it by the virtual `/rustc/<commit>/library/...`, so the same unit gave other bytes (and a path of the machine in them) on the machines that have the component, and the leak check cannot see it where the sysroot is the default rustup home. Cargo's `trim-paths` gives this remap only for some profiles; this adds it when the command line has none for that directory. It is placed by the caller before Cargo's remaps (the last matching one wins) and names a path that does not exist where the component is missing, where it changes nothing. `[]` when the sysroot or the commit is unknown. */
export function rustSourceRemapArgumentsV1(args:readonly string[],sysroot:string|undefined,commit:string|undefined):readonly string[]{
 if(sysroot===undefined||sysroot===""||commit===undefined)return[];
 const trimmed=sysroot.replace(/[\\/]+$/u,""),from=trimmed+(trimmed.includes("\\")?"\\":"/")+["lib","rustlib","src","rust"].join(trimmed.includes("\\")?"\\":"/");
 return remapsOfV1(args).some(row=>row.from.replace(/[\\/]+$/u,"")===from)?[]:[`--remap-path-prefix=${from}=/rustc/${commit}`];
}

/** 🌐️ The remap that gives a unit of every crate type (proc-macro, cdylib, dylib, bin, rlib, staticlib, a build script or a test binary) the same bytes in every checkout: the compiler runs in the workspace root and records it (the compilation directory of the debug information, the names of its sources, the panic locations of `file!()`), so a unit held the path of the machine it was built on and was shared only between machines with that very path. Appended last (where the compiler gives it precedence) for every compile (`--out-dir` given; the probes of Cargo are left alone) when the command line has no remapping of that directory yet; the key sees it as the role `⟨cargo-workspace⟩`, so every machine keys the same unit alike. What stays: `env!("CARGO_MANIFEST_DIR")` is baked by the compiler before any remapping and is keyed as the root `manifest` (`rootPathsV1`).
 * @see https://doc.rust-lang.org/rustc/command-line-arguments.html#--remap-path-prefix-remap-source-names-in-output */
export function canonicalWorkspaceArgumentsV1(args:readonly string[],cwd:string):readonly string[]{
 if(cwd===""||!isAbsolute(cwd)||argumentValues(args,"--out-dir").length===0||argumentValues(args,"--crate-type").length===0)return args;
 const from=cwd.replace(/[\\/]+$/u,"");
 if(remapsOfV1(args).some(row=>row.from.replace(/[\\/]+$/u,"")===from))return args;
 return Object.freeze([...args,`--remap-path-prefix=${from}=${WORKSPACE_DIRECTORY_NAME}`]);
}

/** 🗺️ The linker flag that leaves the debug map out of a macOS output: the stabs of a linked proc-macro, cdylib, dylib or binary name the object files of the link (below the lane's temporary directory or inside the rlibs of the lane's dependency directory, another one in every run) and the sources by their paths, so the same unit linked in two lanes or two checkouts differs in those bytes; the objects do not outlive the link, a debugger would not find them either. The cost is that a debugger or a backtrace reads no line table from such a binary of macOS (symbol names stay). Given for the units of those crate types that link for macOS, never for another target and never when the command line already says so. */
export function debugMapArgumentsV1(args:readonly string[],platform:NodeJS.Platform=process.platform):readonly string[]{
 if(platform!=="darwin"||!appleLinkV1(args)||args.some(argument=>argument.includes("-Wl,-S")||argument.includes("-Wl,-x")))return[];
 return argumentValues(args,"--crate-type").some(type=>LINKED_CRATE_TYPES.includes(type))?["-Clink-arg=-Wl,-S"]:[];
}

/** 🧷️ Everything the wrapper adds to a local link so that its output holds no path of this machine (`objectRootArgumentsV1`, `installNameArgumentsV1`). */
export const linkRootArgumentsV1=(args:readonly string[],outDir:string,platform:NodeJS.Platform=process.platform):readonly string[]=>[...objectRootArgumentsV1(args,outDir,platform),...installNameArgumentsV1(args,platform)];

/** 🧷️ Spells the crate root of a compiler command line in its normal form (`a/b/../c.rs` becomes `a/c.rs`), when that names the same file: the compiler records the spelling in every output (names, spans, the crate hash), so one file spelled two ways by two routes (Cargo's `[lib] path = "../../lib.rs"` against an offloaded or module-remapped compile) gives two different outputs under one key. A source through a link, an absolute one or one that cannot be resolved stays as given. */
export function canonicalSourceArgumentsV1(args:readonly string[],source:string,cwd:string):readonly string[]{
 if(source===""||isAbsolute(source))return args;
 const normal=normalize(source),at=args.lastIndexOf(source);
 if(normal===source||at<0)return args;
 try{const spelled=statSync(cwd+sep+source,{bigint:true}),named=statSync(resolve(cwd,normal),{bigint:true});if(spelled.dev!==named.dev||spelled.ino!==named.ino)return args;}catch{return args;}
 return Object.freeze(args.map((argument,index)=>index===at?normal:argument));
}

/** 🧷️ Names the generated-source directory of a build script (`OUT_DIR`, `<build-dir>/<package>/<hash>/out`) the same way in every compile: Cargo derives `<hash>` from the unit identity of its own workspace, so two machines compile one slot with two spellings, the compiler records the spelling of every `include!`d file in the outputs (names, spans, the crate hash) and every dependent of the crate inherits the difference, although the key (which sees the dependency by its interface) is equal. The remapping goes last, where the compiler gives it precedence over the build-directory remapping of Cargo; a unit without `OUT_DIR`, a relative one, or one that is already remapped to this name stays as given.
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script */
export function canonicalOutDirectoryArgumentsV1(args:readonly string[],outDir:string|undefined):readonly string[]{
 if(outDir===undefined||outDir===""||!isAbsolute(outDir))return args;
 if(remapsOfV1(args).some(row=>row.from===outDir&&row.to===OUT_DIRECTORY_NAME))return args;
 return Object.freeze([...args,`--remap-path-prefix=${outDir.replace(/[\\/]+$/u,"")}=${OUT_DIRECTORY_NAME}`]);
}

/** 🖼️ A compilation as one workspace-root frame: the working directory and the command line the compiler gets. */
export type FrameV1=Readonly<{cwd:string;args:readonly string[]}>;

const realPathV1=(path:string):string=>{try{return realpathSync(path);}catch{return path;}};
const inFrameV1=(root:string,path:string):boolean=>path===root||path.startsWith(root.endsWith(sep)?root:root+sep);
const absoluteIn=(base:string,value:string):string=>value===""||isAbsolute(value)?value:resolve(base,value);
const escapedV1=(path:string):string=>path.replaceAll(" ","\\ ");
const KIND_PREFIXED_V1=new Set(["-L"]);
const PATH_FLAGS_V1=new Set(["--out-dir","-o","--sysroot","-L","--extern"]);
const PATH_CODEGEN_V1=["incremental","linker","profile-use","profile-generate","save-temps"];

function pathOptionV1(flag:string,value:string,base:string):string{
 if(flag==="--extern"){const equals=value.indexOf("=");return equals<0?value:value.slice(0,equals+1)+absoluteIn(base,value.slice(equals+1));}
 if(KIND_PREFIXED_V1.has(flag)){const equals=value.indexOf("=");const kind=equals>0&&/^[a-z]+$/u.test(value.slice(0,equals));return kind?value.slice(0,equals+1)+absoluteIn(base,value.slice(equals+1)):absoluteIn(base,value);}
 return absoluteIn(base,value);
}

function codegenPathV1(value:string,base:string):string{
 const equals=value.indexOf("=");
 return equals>0&&PATH_CODEGEN_V1.includes(value.slice(0,equals))?value.slice(0,equals+1)+absoluteIn(base,value.slice(equals+1)):value;
}

type PathRewriteV1=Readonly<{base:string;source:string;named:string;remap?:(spec:string)=>string;codegen?:(value:string)=>string;emit?:(value:string)=>string}>;
/** 🧭️ The command line with every path that is relative to `base` made absolute and the crate root replaced by `named`; `remap`, `codegen` and `emit` rewrite the values of those flags where the caller needs more. */
function absoluteArgumentsV1(args:readonly string[],{base,source,named,remap=spec=>spec,codegen=value=>codegenPathV1(value,base),emit=value=>value}:PathRewriteV1):string[]{
 const rewritten:string[]=[];
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(argument===source&&!isAbsolute(argument)){rewritten.push(named);continue;}
  if(argument==="--remap-path-prefix"){rewritten.push(argument,remap(args[++index]??""));continue;}
  if(argument.startsWith("--remap-path-prefix=")){rewritten.push("--remap-path-prefix="+remap(argument.slice(20)));continue;}
  if(argument==="--emit"){rewritten.push(argument,emit(args[++index]??""));continue;}
  if(argument.startsWith("--emit=")){rewritten.push("--emit="+emit(argument.slice(7)));continue;}
  if(PATH_FLAGS_V1.has(argument)&&index+1<args.length){rewritten.push(argument,pathOptionV1(argument,args[++index]!,base));continue;}
  if(argument==="-C"||argument==="--codegen"){rewritten.push(argument,codegen(args[++index]??""));continue;}
  const joined=/^(--out-dir|--sysroot|--extern)=(.*)$/su.exec(argument)??/^(-[oL])(.+)$/su.exec(argument);
  if(joined){const flag=joined[1]!,equals=argument.startsWith(flag+"=");rewritten.push(flag+(equals?"=":"")+pathOptionV1(flag,joined[2]!,base));continue;}
  if(argument.startsWith("-C")&&argument.length>2){rewritten.push("-C"+codegen(argument.slice(2)));continue;}
  if(argument.startsWith("--codegen=")){rewritten.push("--codegen="+codegen(argument.slice(10)));continue;}
  rewritten.push(argument);
 }
 return rewritten;
}

/** 📭️ The empty directory at `path`, created and spelled as the compiler sees its own working directory: with every link resolved, else a remap of the linked spelling leaves the real one in the output. */
export function neutralDirectoryV1(path:string):string{
 mkdirSync(path,{recursive:true});return realpathSync.native(path);
}

/** 🫙️ The compilation of a unit whose recorded names are relative (`./crate/src/lib.rs`: Cargo's remap of the checkout to `.`), placed in the empty directory `directory` with every path absolute and that directory recorded under the name of the checkout. rustc reads the source of a dependency's macro whenever the name the dependency recorded finds a file from the working directory, and records whether it could (the literal flag of an expanded format string, part of the crate hash): compiled in the checkout it finds it, in the private input root of a worker it does not, so one key had two outputs and every dependent two keys. From an empty directory it finds none anywhere. The remap of that directory goes last, where the compiler gives it precedence: the unit cache, and with it the directory, lies inside the checkout, whose own remap would otherwise record the place of the cache as the working directory. `undefined` where the recorded names are absolute or the directory is not remapped at all.
 * @see https://rustc-dev-guide.rust-lang.org/diagnostics.html
 * @see ../🧪️tests/🙈️unreadable-source/🟦️.ts */
export function neutralFrameV1(input:Readonly<{args:readonly string[];cwd:string;source:string;directory:string}>,exists:(path:string)=>boolean=path=>statSync(path,{throwIfNoEntry:false})?.isFile()===true):FrameV1|undefined{
 const {args,cwd,source,directory}=input,name=remappedNameV1(remapsOfV1(args),cwd);
 if(source===""||name===cwd||/^(?:[\\/]|[A-Za-z]:)/u.test(name))return undefined;
 const codegen=(value:string):string=>{if(value.startsWith("link-arg="))return"link-arg="+value.slice(9).split(",").map(part=>part!==""&&!isAbsolute(part)&&exists(resolve(cwd,part))?resolve(cwd,part):part).join(",");return/^(?:linker=[^\\/]*|save-temps=.*)$/u.test(value)?value:codegenPathV1(value,cwd);};
 const emit=(value:string):string=>value.split(",").map(part=>{const equals=part.indexOf("=");return equals<0?part:part.slice(0,equals+1)+absoluteIn(cwd,part.slice(equals+1));}).join(",");
 const rewritten=absoluteArgumentsV1(args,{base:cwd,source,named:resolve(cwd,source),codegen,emit});
 return Object.freeze({cwd:directory,args:Object.freeze([...rewritten,`--remap-path-prefix=${directory}=${name}`])});
}

const CARGO_SOURCE_V1=/(?:^|[\\/])(?:registry[\\/]src|git[\\/]checkouts)[\\/]/u;

/** 🧭️ The checkout whose root is the one frame of a unit: the declared root when it holds the package (the launcher states it, or a retained snapshot is selected), else the nearest ancestor of the package that is a checkout (it holds `.cargo/config.toml` and `Cargo.toml`, the markers of the repository), else the retained cut (`<state>/c/<digest>`) that holds it, whatever its place: a seal, a task view, a scratch overlay or a second clone. Without it a unit compiled in a checkout the launcher did not name kept Cargo's package frame (its directory remapped to `<name>-<version>`, its source named `src/lib.rs`), so the same bytes keyed differently from the unit compiled in the declared checkout and the cache served neither to the other. A package of the Cargo registry or of a git checkout never has a checkout frame: those are named by the registry, in every place alike. `declared` when no checkout is found.
 * @see https://doc.rust-lang.org/cargo/reference/config.html */
export function frameRootV1(declared:string|undefined,cwd:string,manifest:string|undefined,exists:(path:string)=>boolean=existsSync):string|undefined{
 const place=manifest!==undefined&&isAbsolute(manifest)?manifest:cwd;
 if(!isAbsolute(place)||CARGO_SOURCE_V1.test(place.split(sep).join("/")+"/"))return declared;
 if(declared!==undefined&&isAbsolute(declared)&&inFrameV1(realPathV1(declared),realPathV1(place)))return declared;
 for(let directory=resolve(place);;){
  if(exists(join(directory,".cargo","config.toml"))&&exists(join(directory,"Cargo.toml")))return directory;
  const parent=dirname(directory);
  if(parent===directory)return checkoutSnapshotRootOfV1(place)??declared;
  directory=parent;
 }
}

/** 🖼️ The one frame every unit of a workspace is compiled in: the workspace root as working directory, the crate root named by its path below it and Cargo's own remap of the working directory moved to the root. A unit Cargo compiles in its package directory (a path dependency of another workspace, such as a plugin workspace) and the same unit compiled as a member of the root workspace then give the same compiler input, the same recorded names (the compiler hashes the remapped working directory into the crate hash, so a package directory named `.` and the root named `.` are two crates) and so the same bytes. Every path of the command line that is relative to the old directory becomes absolute. `undefined` when the unit is not compiled in its package directory, the package lies outside the workspace or the source is not inside it.
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-env */
export function workspaceFrameV1(input:Readonly<{args:readonly string[];cwd:string;manifest:string|undefined;workspace:string|undefined;source:string}>):FrameV1|undefined{
 const {args,cwd,manifest,workspace,source}=input;
 if(manifest===undefined||workspace===undefined||!isAbsolute(manifest)||!isAbsolute(workspace)||!isAbsolute(cwd)||source===""||!source.endsWith(".rs"))return undefined;
 if(CARGO_SOURCE_V1.test(manifest.split(sep).join("/")+"/"))return undefined;
 const here=realPathV1(cwd),package_=realPathV1(manifest),root=realPathV1(workspace);
 if(here!==package_||here===root||!inFrameV1(root,here))return undefined;
 const crate=resolve(cwd,source),real=realPathV1(crate);
 if(!inFrameV1(root,real))return undefined;
 const remapFrom=(spec:string):string=>{const cut=spec.lastIndexOf("=");if(cut<=0)return spec;const from=spec.slice(0,cut).replace(/[\\/]+$/u,"");return realPathV1(from)===here||from===cwd?root.replace(/[\\/]+$/u,"")+spec.slice(cut):spec;};
 const rewritten=absoluteArgumentsV1(args,{base:cwd,source,named:relative(root,real).split(sep).join("/"),remap:remapFrom});
 return Object.freeze({cwd:workspace,args:Object.freeze(rewritten)});
}

const unescapedV1=(path:string):string=>path.replaceAll("\\ "," ");

/** 🫙️ The dependency file of a unit compiled in the neutral directory (see {@link neutralFrameV1}), spelled as the compiler writes it in the frame: every path below `frame` relative to it, so one unit has one dependency file; the outputs (below `output`), foreign paths and the values of environment lines stay. */
export function frameDepInfoV1(text:string,frame:string,output:string):string{
 const below=(path:string):string=>escapedV1(path.endsWith(sep)?path:path+sep),inside=below(frame),written=below(output);
 return text.split(/((?<!\\)[ \n])/u).map(token=>token.startsWith(inside)&&!token.startsWith(written)?token.slice(inside.length):token).join("");
}

/** 🔖️ The dependency file of a unit as Cargo reads it: the canonical file name suffix replaced by Cargo's and every path that is relative to the frame's directory spelled relative to the directory Cargo compiled the unit in (Cargo resolves the paths of the dependency file against its own working directory, so it would look for a file that does not exist). The paths of the checksum lines (`# checksum:`, what Cargo compares under `checksum-freshness`) follow the same rule, the other comment lines (`# env-dep:`) stay as they are. */
export function cargoDepInfoV1(text:string,input:Readonly<{canonical:string;cargo:string;frame:string;cargoCwd:string}>):string{
 const renamed=input.canonical===""||input.canonical===input.cargo?text:text.split(input.canonical).join(input.cargo);
 if(input.frame===input.cargoCwd)return renamed;
 const spell=(token:string):string=>{
  const colon=token.endsWith(":"),path=unescapedV1(colon?token.slice(0,-1):token);
  if(path===""||isAbsolute(path))return token;
  return escapedV1(relative(input.cargoCwd,resolve(input.frame,path)).split(sep).join("/"))+(colon?":":"");
 };
 const checksum=(line:string):string=>{
  const match=/^(# checksum:\S+ file_len:\d+ )(.+)$/u.exec(line);if(!match)return line;
  const path=match[2]!;return path.includes("\\ ")?match[1]+spell(path):match[1]+unescapedV1(spell(escapedV1(path)));
 };
 return renamed.split("\n").map(line=>line.startsWith("#")?checksum(line):line.trim()===""?line:line.split(/(?<!\\) /u).map(spell).join(" ")).join("\n");
}

/** 🖋️ Rewrites the dependency file of a unit that keeps the name the compiler gave it (Cargo asked for no second name) for Cargo's directory, see {@link cargoDepInfoV1}. Once per finished file: a second call would read paths already spelled for Cargo as paths of the frame. */
export function spellCargoDepInfoV1(path:string,input:Readonly<{frame:string;cargoCwd:string}>):void{
 if(input.frame===input.cargoCwd)return;
 const temporary=path+"."+process.pid+"-"+randomBytes(4).toString("hex")+".cargo-name.tmp";
 try{writeFileSync(temporary,cargoDepInfoV1(readFileSync(path,"utf8"),{...input,canonical:"",cargo:""}));renameSync(temporary,path);}
 finally{rmSync(temporary,{force:true});}
}

/** 🔖️ The directories and names of one linking, see {@link linkCargoNamesV1}. */
export type CargoLinkV1=Readonly<{directory:string;canonical:string;cargo:string;frame:string;cargoCwd:string}>;

/** 🔖️ Links one file of a unit under the name Cargo expects (a hard link, a copy where the filesystem refuses one; a rename between two names of one file does nothing and keeps the temporary, so it is removed after the rename; the dependency file rewritten for Cargo's directory, see {@link cargoDepInfoV1}) through a temporary that carries the process and a random suffix, so two linkers of one unit (a stale wrapper of a failed pass beside the restarted one) never delete each other's temporary. The compiler wrote the file under the canonical suffix of `-C extra-filename`, Cargo looks for its own. Returns the new path, `undefined` when the name holds no canonical suffix. */
export function linkCargoNameV1(path:string,input:CargoLinkV1):string|undefined{
 const {canonical,cargo}=input,name=basename(path);
 if(canonical===""||cargo===""||canonical===cargo||!name.includes(canonical)||name.endsWith(".tmp"))return undefined;
 const target=resolve(dirname(path),name.split(canonical).join(cargo)),temporary=target+"."+process.pid+"-"+randomBytes(4).toString("hex")+".cargo-name.tmp";
 try{
  rmSync(temporary,{force:true});
  if(name.endsWith(".d")){writeFileSync(temporary,cargoDepInfoV1(readFileSync(path,"utf8"),input));}
  else{try{linkSync(path,temporary);}catch{copyFileSync(path,temporary);}}
  renameSync(temporary,target);rmSync(temporary,{force:true});return target;
 }catch{rmSync(temporary,{force:true});return undefined;}
}

/** 🔖️ Links every output of a unit under the name Cargo expects: each file of the directory whose name holds the canonical suffix (the sidecar files of the cache included), see {@link linkCargoNameV1}. Returns the names it wrote. */
export function linkCargoNamesV1(input:CargoLinkV1):readonly string[]{
 if(input.canonical===""||input.cargo===""||input.canonical===input.cargo)return[];
 return readdirSync(input.directory).flatMap(name=>name.includes(input.canonical)?[linkCargoNameV1(resolve(input.directory,name),input)??[]].flat():[]);
}

/** 📣️ Hands the messages of a unit that a peer compiled to Cargo (`write`) only after every output carries the name Cargo looks for ({@link linkCargoNamesV1}): Cargo starts the dependants of a pipelined unit the moment it reads the metadata announcement, and the peer's outputs hold the canonical suffix, so naming them afterwards left a window in which a dependant failed with `extern location ... does not exist`. A link that fails never withholds the messages.
 * @see https://doc.rust-lang.org/rustc/json.html#artifact-notifications */
export function announceLinkedUnitV1(link:CargoLinkV1|undefined,messages:Readonly<{stdout:string;stderr:string}>,write:(stdout:string,stderr:string)=>void):void{
 if(link!==undefined)try{linkCargoNamesV1(link);}catch{}
 write(messages.stdout,messages.stderr);
}
