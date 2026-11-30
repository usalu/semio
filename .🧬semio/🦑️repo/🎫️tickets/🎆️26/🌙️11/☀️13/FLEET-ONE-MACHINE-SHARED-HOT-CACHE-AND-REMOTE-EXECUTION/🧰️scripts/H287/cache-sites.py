import sys, os
sys.path.insert(0, os.path.dirname(__file__))
import stage as S
SPS = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
ST = SPS + "H287/stage-3"
S.init(ST, "H287-cargo-home-remap-and-line-tables", "H287", "Registry and git sources are remapped out of every unit (portable across cargo homes); the macOS debug map is left out by default and kept on request (SEMIO_CARGO_LINE_TABLES) in a separately keyed, never shared unit", ["H281-directory-manifest-and-workspace-remap", "H284-portable-units"])
U = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/"
def edit(rel, derive, pairs):
    S.add(ST, rel, derive_from=SPS + derive + "/tree/" + rel)
    p = os.path.join(ST, "tree", rel)
    s = open(p).read()
    for o, n in pairs:
        assert s.count(o) == 1, (rel, o[:70], s.count(o))
        s = s.replace(o, n)
    open(p, "w").write(s)
R = U + "🧭️remap/🟦️.ts"
edit(R, "H284/stage-2", [
('/** 🧷️ Everything the wrapper adds to a local link',
'''/** 📦️ The remaps that take the cargo source cache out of a unit: a crate from the registry or a git checkout is compiled from an absolute path below `CARGO_HOME` (`<home>/registry/src/<index>/<crate>/src/lib.rs`, `<home>/git/checkouts/...`), which the compiler records in the debug information, the panic locations and `file!()`, so the unit held the cargo home of the machine it was built on and was shared only between machines with that very home. Appended last (where the compiler gives it precedence) for every compile (`--out-dir` given), once per cache folder the command line does not remap yet; the key sees them as the roles `⟨cargo-registry-src⟩` and `⟨cargo-git-checkouts⟩` (`machineNeutralRemapV1`), so every machine keys the same unit alike. `args` unchanged without an absolute cargo home.
 * @see https://doc.rust-lang.org/rustc/command-line-arguments.html#--remap-path-prefix-remap-source-names-in-output */
export function canonicalCargoSourceArgumentsV1(args:readonly string[],cargoHome:string|undefined):readonly string[]{
 if(cargoHome===undefined||cargoHome===""||!isAbsolute(cargoHome)||argumentValues(args,"--out-dir").length===0)return args;
 const home=cargoHome.replace(/[\\\\/]+$/u,""),separator=home.includes("\\\\")?"\\\\":"/",remaps=remapsOfV1(args);
 const added=CARGO_SOURCE_FOLDERS.flatMap(([relative,to])=>{const from=home+separator+relative.split("/").join(separator);return remaps.some(row=>row.from.replace(/[\\\\/]+$/u,"")===from)?[]:[`--remap-path-prefix=${from}=${to}`];});
 return added.length===0?args:Object.freeze([...args,...added]);
}

/** 🔬️ Whether the developer asked for the line tables of macOS binaries (`SEMIO_CARGO_LINE_TABLES=1`): the debug map stays in the linked output so the dSYM that rustc builds beside it gives file and line to a backtrace or a debugger. Such a unit names the objects of its link, so it is keyed apart from the portable unit (`⟨line-tables⟩`), is never shared and is not offloaded. */
export const lineTablesV1=(environment:Readonly<Record<string,string|undefined>>):boolean=>environment.SEMIO_CARGO_LINE_TABLES==="1";

/** 🧷️ Everything the wrapper adds to a local link'''),
('const MACHINE_ROOTS:', 'const CARGO_SOURCE_FOLDERS:readonly (readonly [string,string])[]=[["registry/src","/cargo/registry/src"],["git/checkouts","/cargo/git/checkouts"]];\nconst MACHINE_ROOTS:'),
('export function debugMapArgumentsV1(args:readonly string[],platform:NodeJS.Platform=process.platform):readonly string[]{\n if(platform!=="darwin"||',
 'export function debugMapArgumentsV1(args:readonly string[],platform:NodeJS.Platform=process.platform,lineTables:boolean=false):readonly string[]{\n if(lineTables||platform!=="darwin"||'),
('The cost is that a debugger or a backtrace reads no line table from such a binary of macOS (symbol names stay).', 'The cost is that a debugger or a backtrace reads no line table from such a binary of macOS (symbol names stay); `lineTables` (`lineTablesV1`) keeps the map for a developer who asks, in a unit that is keyed apart and not shared.'),
])
S_ = U + "📜️script.ts"
edit(S_, "H281/stage-A", [
('canonicalOutDirectoryArgumentsV1,canonicalSourceArgumentsV1,canonicalWorkspaceArgumentsV1,debugMapArgumentsV1,linkRootArgumentsV1,', 'canonicalCargoSourceArgumentsV1,canonicalOutDirectoryArgumentsV1,canonicalSourceArgumentsV1,canonicalWorkspaceArgumentsV1,debugMapArgumentsV1,lineTablesV1,linkRootArgumentsV1,'),
(' argv=canonicalWorkspaceArgumentsV1(argv,cwd);\n', ' argv=canonicalWorkspaceArgumentsV1(argv,cwd);\n argv=canonicalCargoSourceArgumentsV1(argv,toolRootsV1(environment,undefined).cargoHome);\n'),
('...debugMapArgumentsV1(args),', '...debugMapArgumentsV1(args,process.platform,lineTablesV1(environment)),'),
('...covered?[["⟨recorded-name⟩",remappedNameV1(remaps,cwd)] as [string,string],["⟨output-root-scan⟩",policy.key.outputRootScanVersion] as [string,string]]:[]]});', '...covered?[["⟨recorded-name⟩",remappedNameV1(remaps,cwd)] as [string,string],["⟨output-root-scan⟩",policy.key.outputRootScanVersion] as [string,string]]:[],...lineTablesV1(environment)&&debugMapArgumentsV1(args).length>0?[["⟨line-tables⟩","1"] as [string,string]]:[]]});'),
('  const mode=offloadModeV1(environment);\n  if(mode==="never")return undefined;\n', '  const mode=offloadModeV1(environment);\n  if(mode==="never"||lineTablesV1(environment)&&debugMapArgumentsV1(args).length>0)return undefined;\n'),
])
