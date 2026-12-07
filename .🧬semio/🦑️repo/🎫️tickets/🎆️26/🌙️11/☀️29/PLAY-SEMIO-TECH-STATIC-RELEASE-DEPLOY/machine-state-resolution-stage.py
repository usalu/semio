#!/usr/bin/env python3
import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(__file__).resolve().parents[7]
STAGE = HERE / "🗑️generated" / "r"
SRC = HERE / "machine-state-resolution-src"

FW = "🧰️framework/"
STATE = FW + "🔨️modules/🏃️process/🏗️build/🏠️machine-state/"
REPO = FW + "🛍️products/🦑️repo/🔨️modules/"
LIB = REPO + "📚️library/🏗️build/"
LAUNCH = REPO + "🚀️launcher/"
CLI = REPO + "⌨️cli/🧭️repo-cli/"
GOROOT = LAUNCH + "📦️packages/🐹️go/🧭️workspace-root/🐹️.go"
GOTEST = LAUNCH + "🧪️tests/🏠️machine-state/🐹️.go"
DAEMON = REPO + "🎛️dashboard/🌀️daemon/📦️packages/🦀️rust/Cargo.toml"

TS = STATE + "🟦️.ts"
RS = STATE + "🦀️.rs"
PY = STATE + "🧪️tests/🐍️protection.py"
TSTEST = STATE + "🧪️tests/🛡️protection.test.ts"
FIXTURE = STATE + "🧪️tests/🧫️fixtures/resolution.json"
SNAPSHOT = LIB + "📸️snapshot/🟦️.ts"
READ = LIB + "📸️snapshot/📌️read/🟦️.ts"
GATE = LIB + "🦀️rust-change/🚦️gate/🟦️.ts"
HOST = LIB + "🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs"
IDENTITY = LIB + "🏡️resident/🚪️client/🩺️status/🪪️identity/🦀️.rs"
WORKSPACE = LAUNCH + "📥️install/🔗️workspace.mjs"
RUNTIME = LAUNCH + "📥️install/🧊️runtime.mjs"
WARDEN = FW + "🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts"
REPLICA = REPO + "🤝️shared-worktree/🔁️replica/📜️script.ts"
LOCK = "Cargo.lock"
DAEMON_LIFECYCLE = REPO + "🎛️dashboard/🌀️daemon/🚦️lifecycle/🦀️.rs"
GOMAIN = LAUNCH + "📦️packages/🐹️go/📦️main/🐹️.go"

TS_IMPORT_STATE = "🏠️machine-state/🟦️.ts"

TS_RESOLVE = '''/** 🚝️ The one resolution of the machine state of a checkout, the same in every language and every process (`./🧪️tests/🧫️fixtures/resolution.json`): the declaration of the machine, never overridden; else `undefined` when the canonical checkout holds provisioned state of its own; else the protected default of a checkout in a protected folder; else `undefined`, which means `<root>/.cache`. Without a declaration a platform without protected folders answers before it touches the file system. A long-lived process resolves once and writes the answer into its own environment (`machineStateDeclareV1`) before it spawns children. @see ./🧬️schema/🔣️.json */
export function machineStateResolveV1(root:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:string=process.platform,home?:string):string|undefined{
 const declared=machineStateDirectoryV1(environment);
 if(declared!==undefined)return declared;
 if(!Q.platforms.includes(platform))return undefined;
 let canonical=root;try{canonical=realpathSync(root);}catch{canonical=root;}
 return machineStateProvisionedV1(canonical)?undefined:machineStateDefaultDirectoryV1(canonical,platform,home??homedir());
}

'''

TS_DECLARE_OLD = '''export function machineStateDeclareV1(root:string,environment:Record<string,string|undefined>=process.env,platform:string=process.platform,home:string=homedir()):string|undefined{
 const declared=machineStateDirectoryV1(environment);
 if(declared!==undefined)return declared;
 let canonical=root;try{canonical=realpathSync(root);}catch{canonical=root;}
 if(machineStateProvisionedV1(canonical))return undefined;
 const chosen=machineStateDefaultDirectoryV1(canonical,platform,home);
 if(chosen!==undefined)environment[P.environment]=chosen;
 return chosen;
}'''
TS_DECLARE_NEW = '''export function machineStateDeclareV1(root:string,environment:Record<string,string|undefined>=process.env,platform:string=process.platform,home?:string):string|undefined{
 const chosen=machineStateResolveV1(root,environment,platform,home);
 if(chosen!==undefined&&machineStateDirectoryV1(environment)===undefined)environment[P.environment]=chosen;
 return chosen;
}'''

TS_TEST_VECTORS = ''' test("every resolution vector resolves as authored",()=>{
  if(process.platform==="win32")return;
  const canonical=(path:string):string=>{try{return realpathSync(path);}catch{return path;}};
  for(const row of resolution){
   const tmp=realpathSync(mkdtempSync(join(tmpdir(),"resolve-")));
   try{
    for(const entry of row.directories??[])mkdirSync(join(tmp,entry),{recursive:true});
    for(const entry of row.files??[])writeFileSync(join(tmp,entry),"");
    for(const link of row.links??[]){mkdirSync(dirname(join(tmp,link.path)),{recursive:true});symlinkSync(join(tmp,link.to),join(tmp,link.path));}
    const fill=(text:string):string=>text.replaceAll("$tmp",tmp),declaration=row.declarationLength===undefined?row.declaration:"/"+"x".repeat(row.declarationLength-1),root=fill(row.root),
     environment:Record<string,string|undefined>=declaration===undefined?{}:{[MACHINE_STATE_PROTOCOL_V1.environment]:declaration},
     expected=row.expected===null?undefined:row.expected==="$declaration"?declaration:fill(row.expected).replace("<id>",createHash("sha256").update(canonical(root)).digest("hex").slice(0,MACHINE_STATE_PROTECTION_V1.identityCharacters));
    expect([row.name,machineStateResolveV1(root,environment,row.platform,fill(row.home))]).toEqual([row.name,expected]);
   }finally{rmSync(tmp,{recursive:true,force:true});}
  }
 });
 test("resolve never writes and declare writes exactly what resolve answers",()=>{
  const d=fixture.default,environment:Record<string,string|undefined>={};
  expect(machineStateResolveV1(d.root,environment,d.platform,fixture.home)).toBe(machineStateDefaultDirectoryV1(d.root,d.platform,fixture.home));
  expect(environment).toEqual({});
  expect(machineStateDeclareV1(d.root,environment,d.platform,fixture.home)).toBe(environment[MACHINE_STATE_PROTOCOL_V1.environment]);
 });
 test("the probe program is the first pinned bun of the tools image",()=>{'''

RS_HEAD_OLD = '''static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("machine-state protocol"));
'''
RS_HEAD_NEW = RS_HEAD_OLD + '''
fn platform() -> &'static str {
    match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other }
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default()
}

fn lower(path: &Path) -> String {
    normalize(path).to_string_lossy().replace('\\\\', "/").trim_end_matches('/').to_lowercase()
}

fn protected(path: &Path, platform: &str, home: &Path) -> bool {
    let rules = &SCHEMA["definitions"]["Protection"]["const"];
    let names = |key: &str| rules[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    if !names("platforms").iter().any(|name| name == platform) { return false; }
    let target = lower(path);
    let inside = |folder: &Path| { let base = lower(folder); target == base || target.starts_with(&format!("{base}/")) };
    names("absoluteFolders").iter().any(|folder| inside(Path::new(folder))) || names("homeFolders").iter().any(|folder| inside(&home.join(folder)))
}

fn provisioned(root: &Path) -> bool {
    let rules = &SCHEMA["definitions"]["Protection"]["const"];
    let path = rules["provisioned"].as_array().into_iter().flatten().filter_map(Value::as_str).fold(root.to_path_buf(), |path, part| path.join(part));
    std::fs::symlink_metadata(path).is_ok_and(|facts| facts.is_dir())
}
'''

RS_RESOLVE = '''/// 🚈️ The one resolution of the machine state of a checkout, the same in every language and process (`🧪️tests/🧫️fixtures/resolution.json`): the declaration of the machine, never overridden; else `None` when the canonical checkout holds provisioned state of its own; else the protected default `<home>/<stateFolder>/<sha256(canonical root)[..8]>` of a checkout in a protected folder; else `None`, which means `<root>/.cache`.
pub(crate) fn resolve(root: &Path, env: &dyn Fn(&str) -> Option<String>, platform: &str, home: &Path) -> Option<PathBuf> {
    if let Some(directory) = declared(env) { return Some(directory); }
    let rules = &SCHEMA["definitions"]["Protection"]["const"];
    if !rules["platforms"].as_array()?.iter().any(|name| name == platform) { return None; }
    let canonical = std::fs::canonicalize(root).unwrap_or_else(|_| normalize(root));
    if !protected(&canonical, platform, home) || provisioned(&canonical) { return None; }
    let digest = semio_framework_hash::sha256_hex(canonical.to_str()?.as_bytes());
    Some(home.join(rules["stateFolder"].as_str()?).join(&digest[..rules["identityCharacters"].as_u64()? as usize]))
}

/// 🚎️ Resolves the state directory of the checkout once, at the entry of a process, and writes it into the environment of the process when the machine declared none: every path helper reads only the declaration, so the process, its children and every other process of the checkout agree.
pub(crate) fn export(root: &Path) {
    let env = |name: &str| std::env::var(name).ok();
    if declared(&env).is_some() { return; }
    let Some(directory) = resolve(root, &env, platform(), &home()) else { return };
    if let Some(name) = SCHEMA["definitions"]["Protocol"]["const"]["environment"].as_str() { std::env::set_var(name, directory); }
}

/// 🧭️ Routes machine-owned cache'''

RS_TEST = '''    #[cfg(unix)]
    #[test]
    fn shared_machine_state_resolution_vectors() {
        let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/resolution.json")).unwrap();
        for (index, row) in rows.iter().enumerate() {
            let temporary = std::env::temp_dir().join(format!("machine-state-resolution-{}-{index}", std::process::id()));
            std::fs::create_dir_all(&temporary).unwrap();
            let tmp = std::fs::canonicalize(&temporary).unwrap();
            let fill = |text: &str| text.replace("$tmp", tmp.to_str().unwrap());
            let list = |key: &str| row[key].as_array().into_iter().flatten().map(|entry| entry.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            for entry in list("directories") { std::fs::create_dir_all(tmp.join(entry)).unwrap(); }
            for entry in list("files") { std::fs::write(tmp.join(entry), "").unwrap(); }
            for link in row["links"].as_array().into_iter().flatten() {
                let at = tmp.join(link["path"].as_str().unwrap());
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(tmp.join(link["to"].as_str().unwrap()), &at).unwrap();
            }
            let declaration = match row["declarationLength"].as_u64() {
                Some(length) => Some(format!("/{}", "x".repeat(length as usize - 1))),
                None => row["declaration"].as_str().map(str::to_owned),
            };
            let env = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| declaration.clone()).flatten();
            let root = PathBuf::from(fill(row["root"].as_str().unwrap()));
            let canonical = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
            let id = semio_framework_hash::sha256_hex(canonical.to_str().unwrap().as_bytes())[..8].to_owned();
            let expected = match row["expected"].as_str() {
                None => None,
                Some("$declaration") => declaration.clone().map(PathBuf::from),
                Some(text) => Some(PathBuf::from(fill(text).replace("<id>", &id))),
            };
            let home = fill(row["home"].as_str().unwrap());
            let got = resolve(&root, &env, row["platform"].as_str().unwrap(), Path::new(&home));
            assert_eq!(got, expected.map(|path| normalize(&path)), "{row}");
            std::fs::remove_dir_all(&temporary).unwrap();
        }
    }

    #[test]
    fn shared_machine_state_routing_vectors() {'''

GO_RESOLVE = '''// 🚊️ResolveMachineState is the one resolution of the state directory of a checkout, the same in every language and process (fixture `🧪️tests/🧫️fixtures/resolution.json` of the TypeScript machine-state module): the declared directory, never overridden; else "" when the canonical checkout holds provisioned state of its own; else the protected default of a checkout in a protected folder; else "", which means `<root>/.cache`. Same value as `machineStateResolveV1`.
func ResolveMachineState(env Environment, goos, home, root string) string {
	if declared := machineStateDirectory(env); declared != "" {
		return declared
	}
	if goos != machineStateProtectedPlatform {
		return ""
	}
	canonical := root
	if resolved, err := filepath.EvalSymlinks(root); err == nil {
		canonical = resolved
	}
	if machineStateProvisioned(canonical) {
		return ""
	}
	return defaultMachineStateDirectory(goos, home, canonical)
}

// 🚋️ExportMachineState resolves the state directory of the checkout once, at the entry of the process, and writes it into the environment when the machine declared none: `MachinePath` reads only the declaration, so the process, its children and every other process of the checkout agree.
func ExportMachineState(root string) {
	if machineStateDirectory(os.Getenv) != "" {
		return
	}
	home, _ := os.UserHomeDir()
	if directory := ResolveMachineState(os.Getenv, runtime.GOOS, home, root); directory != "" {
		_ = os.Setenv(machineStateEnvironment, directory)
	}
}

// 🧭️MachinePath is'''

GO_PATH_OLD = '''	directory := machineStateDirectory(env)
	if directory == "" && !machineStateProvisioned(root) {
		if home, err := os.UserHomeDir(); err == nil {
			directory = defaultMachineStateDirectory(runtime.GOOS, home, root)
		}
	}
	if directory == "" {'''
GO_PATH_NEW = '''	home, _ := os.UserHomeDir()
	directory := ResolveMachineState(env, runtime.GOOS, home, root)
	if directory == "" {'''

GO_TEST = '''
// 🚊️Every vector of the shared resolution fixture resolves as authored: declaration, provisioned, protected default, none.
func TestResolveMachineStateSharedVectors(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("the vectors are spelled in POSIX paths")
	}
	raw, err := os.ReadFile("../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/resolution.json")
	if err != nil {
		t.Fatal(err)
	}
	var rows []struct {
		Name              string
		Platform          string
		Home              string
		Root              string
		Declaration       *string
		DeclarationLength int
		Directories       []string
		Files             []string
		Links             []struct{ Path, To string }
		Expected          *string
	}
	if err := json.Unmarshal(raw, &rows); err != nil {
		t.Fatal(err)
	}
	for _, row := range rows {
		tmp, err := filepath.EvalSymlinks(t.TempDir())
		if err != nil {
			t.Fatal(err)
		}
		fill := func(text string) string { return strings.ReplaceAll(text, "$tmp", tmp) }
		for _, entry := range row.Directories {
			if err := os.MkdirAll(filepath.Join(tmp, entry), 0o755); err != nil {
				t.Fatal(err)
			}
		}
		for _, entry := range row.Files {
			if err := os.WriteFile(filepath.Join(tmp, entry), nil, 0o644); err != nil {
				t.Fatal(err)
			}
		}
		for _, link := range row.Links {
			at := filepath.Join(tmp, link.Path)
			if err := os.MkdirAll(filepath.Dir(at), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.Symlink(filepath.Join(tmp, link.To), at); err != nil {
				t.Fatal(err)
			}
		}
		declaration := ""
		if row.DeclarationLength > 0 {
			declaration = "/" + strings.Repeat("x", row.DeclarationLength-1)
		} else if row.Declaration != nil {
			declaration = *row.Declaration
		}
		root := fill(row.Root)
		canonical := root
		if resolved, err := filepath.EvalSymlinks(root); err == nil {
			canonical = resolved
		}
		sum := sha256.Sum256([]byte(canonical))
		want := ""
		if row.Expected != nil {
			want = strings.ReplaceAll(fill(*row.Expected), "<id>", hex.EncodeToString(sum[:])[:8])
			if *row.Expected == "$declaration" {
				want = declaration
			}
		}
		got := ResolveMachineState(environment(map[string]string{machineStateEnvironment: declaration}), row.Platform, fill(row.Home), root)
		if got != want {
			t.Fatalf("%s: got %q want %q", row.Name, got, want)
		}
	}
}
'''

WARDEN_OLD_A = 'const argv=process.argv.slice(2),directoryAt='
WARDEN_NEW_A = 'const workspace=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!;machineStateDeclareV1(workspace);\nconst argv=process.argv.slice(2),directoryAt='
WARDEN_OLD_B = 'createRealDiskWatermarkV1({workspace:fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,wardenDirectory'
WARDEN_NEW_B = 'createRealDiskWatermarkV1({workspace,wardenDirectory'


WORKSPACE_RS = REPO + "🏠️workspace/🦀️.rs"
CLI_MAIN = REPO + "⌨️cli/🚪️entrypoint/🦀️.rs"
FIND_OLD = """/// 🧭️ Selects the nearest workspace or Git checkout, falling back to the canonical starting directory.
pub fn find_repo_root(start_dir: &Path) -> PathBuf {
    let dir = match fs::canonicalize(start_dir) {
        Ok(resolved) => strip_verbatim(&resolved),
        Err(_) => start_dir.to_path_buf(),
    };
    if let Some(found) = ascend(&dir, |candidate| { let marker = candidate.join(".git"); marker.is_dir() || marker.is_file() || is_workspace_root(candidate) }) {
        return found;
    }
    dir
}"""
FIND_NEW = """/// 🚟️ Finds the nearest workspace or Git checkout at or above the canonical starting directory, `None` when there is none.
pub fn discover_repo_root(start_dir: &Path) -> Option<PathBuf> {
    ascend(&canonical_start(start_dir), |candidate| { let marker = candidate.join(".git"); marker.is_dir() || marker.is_file() || is_workspace_root(candidate) })
}

fn canonical_start(start_dir: &Path) -> PathBuf {
    fs::canonicalize(start_dir).map_or_else(|_| start_dir.to_path_buf(), |resolved| strip_verbatim(&resolved))
}

/// 🧭️ Selects the nearest workspace or Git checkout, falling back to the canonical starting directory.
pub fn find_repo_root(start_dir: &Path) -> PathBuf {
    discover_repo_root(start_dir).unwrap_or_else(|| canonical_start(start_dir))
}"""
EXPORT_OLD = """pub(super) fn selected_repository() -> Option<&'static std::path::Path> {"""
EXPORT_NEW = """/// 🚁️ Exports the machine state of the checkout around `start` when no repository was selected, so a native handler and every child resolve the same state root; outside any checkout nothing is exported.
pub fn export_discovered_machine_state(start: &std::path::Path) {
    if let Some(root) = semio_framework_repo_workspace::discover_repo_root(start) { super::machine_state::export(&root); }
}

pub(super) fn selected_repository() -> Option<&'static std::path::Path> {"""
MAIN_OLD = """    if let Some(root) = &root {
        entrypoint::bind_repository(root);
        std::env::set_var("SEMIO_WORKSPACE_ROOT", root);
    }"""
MAIN_NEW = """    if let Some(root) = &root {
        entrypoint::bind_repository(root);
        std::env::set_var("SEMIO_WORKSPACE_ROOT", root);
    } else if let Ok(cwd) = std::env::current_dir() {
        entrypoint::export_discovered_machine_state(&cwd);
    }"""


def edits():
    return {
        TS: [
            ("/** 🩺️ The first pinned bun of the tools image", TS_RESOLVE + "/** 🩺️ The first pinned bun of the tools image"),
            (TS_DECLARE_OLD, TS_DECLARE_NEW),
            ("/** 🏷️ Declares the default state directory in `environment` when the checkout is protected, holds no provisioned state of its own and the machine declared none, so that every child process and the Rust tools inherit it; returns the effective declaration. A declaration of the machine is never overridden. */", "/** 🏷️ Resolves the state directory of the checkout (`machineStateResolveV1`) and writes it into `environment` when the machine declared none, so that every child process and the Rust tools inherit it; returns the resolution. A declaration of the machine is never overridden. */"),
        ],
        TSTEST: [
            ('import {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";', 'import {createHash} from "node:crypto";\nimport {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";'),
            ('import {join} from "node:path";', 'import {dirname,join} from "node:path";'),
            ("machineStateProtectedV1,machineStateProvisionedV1} from", "machineStateProtectedV1,machineStateProvisionedV1,machineStateResolveV1} from"),
            ('import fixture from "./🧫️fixtures/protection.json" with {type:"json"};', 'import fixture from "./🧫️fixtures/protection.json" with {type:"json"};\nimport resolution from "./🧫️fixtures/resolution.json" with {type:"json"};'),
            (' test("the probe program is the first pinned bun of the tools image",()=>{', TS_TEST_VECTORS),
        ],
        RS: [
            (RS_HEAD_OLD, RS_HEAD_NEW),
            ("/// 🧭️ Routes machine-owned cache", RS_RESOLVE),
            ("    #[test]\n    fn shared_machine_state_routing_vectors() {", RS_TEST),
        ],
        GOTEST: [
            ('import (\n	"encoding/json"\n	"os"\n	"path/filepath"\n	"strings"\n	"testing"\n)', 'import (\n	"crypto/sha256"\n	"encoding/hex"\n	"encoding/json"\n	"os"\n	"path/filepath"\n	"runtime"\n	"strings"\n	"testing"\n)'),
        ],
        WARDEN: [
            ('import {fileURLToPath} from "node:url";', 'import {fileURLToPath} from "node:url";\nimport {machineStateDeclareV1} from "../../../' + TS_IMPORT_STATE + '";'),
            (WARDEN_OLD_A, WARDEN_NEW_A),
            (WARDEN_OLD_B, WARDEN_NEW_B),
        ],
        REPLICA: [
            ('import {fileURLToPath,pathToFileURL} from "node:url";', 'import {fileURLToPath,pathToFileURL} from "node:url";\nimport {machineStateDeclareV1} from "../../../../../🔨️modules/🏃️process/🏗️build/' + TS_IMPORT_STATE + '";'),
            ('const root=process.env.SEMIO_FLEET_BOOT_ROOT??resolve(here,"../../../../../..");', 'const root=process.env.SEMIO_FLEET_BOOT_ROOT??resolve(here,"../../../../../..");\nmachineStateDeclareV1(root);'),
        ],
        CLI + "🚪️entrypoint/🦀️.rs": [
            ('    SELECTED_REPOSITORY.set(path.to_path_buf()).expect("one public repository selector");', '    SELECTED_REPOSITORY.set(path.to_path_buf()).expect("one public repository selector");\n    super::machine_state::export(path);'),
            (EXPORT_OLD, EXPORT_NEW),
        ],
        WORKSPACE_RS: [(FIND_OLD, FIND_NEW)],
        CLI_MAIN: [(MAIN_OLD, MAIN_NEW)],
        DAEMON_LIFECYCLE: [
            ("pub fn serve(root: &Path, running: &AtomicBool) -> std::io::Result<()> {\n", "pub fn serve(root: &Path, running: &AtomicBool) -> std::io::Result<()> {\n    super::machine_state::export(root);\n"),
        ],
        GOMAIN: [
            ('	"os/signal"\n', '	"os/signal"\n	"runtime"\n') if False else ('	ctx, stop := signal.NotifyContext(', '	if root, err := launcher.DefaultHost().Root(); err == nil {\n		launcher.ExportMachineState(root)\n	}\n	ctx, stop := signal.NotifyContext('),
        ],
        DAEMON: [
            ("[dependencies]\ndashboard_core =", "[dependencies]\nsemio-framework-hash = { workspace = true }\ndashboard_core ="),
        ],
        LOCK: [
            ('name = "semio-framework-repo-dashboard-daemon"\nversion = "0.1.0"\ndependencies = [\n', 'name = "semio-framework-repo-dashboard-daemon"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-hash",\n'),
        ],
    }


PY_EDITS = [
    ("every `provisioned` case: a checkout keeps its own state when `<root>/.cache/b` is a real directory.", "every `provisioned` case: a checkout keeps its own state when `<root>/.cache/b` is a real directory, and every vector of `🧫️fixtures/resolution.json`: the one resolution (declaration, provisioned, protected default, none) recomputed in temporary directories."),
    ("import json, os, sys, tempfile", "import hashlib, json, os, sys, tempfile"),
    ("FOLDERS = [", 'RESOLUTION = json.load(open(os.path.join(HERE, "🧫️fixtures", "resolution.json"), encoding="utf8"))\nFOLDERS = ['),
    ('def main():\n    mismatches = [row for row in FIXTURE["cases"] if protected(row["platform"], FIXTURE["home"], row["path"]) != row["protected"]] + provisioned_mismatches()', None),
]

PY_RESOLVE = '''def resolve(root, declaration, platform, home):
    if declaration and declaration.startswith("/") and len(declaration.encode("utf-16-le")) // 2 <= 120:
        return os.path.normpath(declaration)
    canonical = os.path.realpath(root)
    if protected(platform, home, canonical) and not provisioned(canonical):
        return home + "/Library/Caches/semio/state/" + hashlib.sha256(canonical.encode("utf8")).hexdigest()[:8]
    return None


def resolution_mismatches():
    found = []
    for row in RESOLUTION:
        with tempfile.TemporaryDirectory() as raw:
            tmp = os.path.realpath(raw)
            fill = lambda text: text.replace("$tmp", tmp)
            for entry in row.get("directories", []):
                os.makedirs(os.path.join(tmp, entry), exist_ok=True)
            for entry in row.get("files", []):
                open(os.path.join(tmp, entry), "w").close()
            for link in row.get("links", []):
                os.makedirs(os.path.dirname(os.path.join(tmp, link["path"])), exist_ok=True)
                os.symlink(os.path.join(tmp, link["to"]), os.path.join(tmp, link["path"]))
            declaration = "/" + "x" * (row["declarationLength"] - 1) if "declarationLength" in row else row.get("declaration")
            root, home = fill(row["root"]), fill(row["home"])
            expected = row["expected"]
            if expected == "$declaration":
                expected = declaration
            elif expected is not None:
                expected = fill(expected).replace("<id>", hashlib.sha256(os.path.realpath(root).encode("utf8")).hexdigest()[:8])
            if resolve(root, declaration, row["platform"], home) != expected:
                found.append(row["name"])
    return found


def main():
    mismatches = [row for row in FIXTURE["cases"] if protected(row["platform"], FIXTURE["home"], row["path"]) != row["protected"]] + provisioned_mismatches() + resolution_mismatches()'''


def sub(text, old, new, rel):
    assert text.count(old) == 1, (rel, text.count(old), old[:90])
    return text.replace(old, new)


def balance(text):
    return tuple(text.count(a) - text.count(b) for a, b in ("{}", "()", "[]"))


def build(read):
    out = {}
    for rel, items in edits().items():
        text = read(rel)
        for old, new in items:
            text = sub(text, old, new, rel)
        out[rel] = text
    text = read(PY)
    for old, new in PY_EDITS:
        text = sub(text, old, new if new is not None else PY_RESOLVE, PY)
    out[PY] = text
    out[GOTEST] += GO_TEST
    out[FIXTURE] = (SRC / "resolution.json").read_text(encoding="utf-8")
    return out


def verify(out, read, stage_tree):
    for rel, text in out.items():
        assert len(rel) < 256 and len(str(stage_tree / rel)) < 256, rel
        if rel.endswith(".json"):
            json.loads(text)
        if rel.endswith(".py"):
            compile(text, rel, "exec")
        if rel == LOCK or rel == FIXTURE:
            continue
        live = read(rel)
        added = tuple(x - y for x, y in zip(balance(text), balance(live)))
        if rel.endswith(".rs"):
            assert added[0] == 0 and added[1] == 0 and added[2] == 0, (rel, added)
        elif rel.endswith((".ts", ".mjs", ".go")):
            assert added[0] == 0 and added[1] == 0 and added[2] == 0, (rel, added)
    emojis = {}
    for rel, text in out.items():
        for marker in ("/** ", "/// ", "// "):
            for line in text.splitlines():
                if line.startswith(marker) or line.lstrip().startswith(marker):
                    word = line.lstrip()[len(marker):].split(" ")[0]
                    if word.startswith(("🚝", "🚈", "🚎", "🚊", "🚋", "🚟", "🚁")):
                        emojis.setdefault(word, set()).add(rel)
    for word, files in emojis.items():
        assert len(files) == 1, (word, files)
    fixture = json.loads(out[FIXTURE])
    assert len(fixture) == 22 and all(row["name"] for row in fixture)
    assert len({row["name"] for row in fixture}) == len(fixture)
    with tempfile.TemporaryDirectory() as raw:
        for rel in (PY, FIXTURE, STATE + "🧪️tests/🧫️fixtures/protection.json"):
            target = Path(raw) / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(out[rel] if rel in out else read(rel), encoding="utf-8")
        run = subprocess.run([sys.executable, "-I", str(Path(raw) / PY)], capture_output=True, text=True)
        assert run.returncode == 0, run.stdout + run.stderr


def main():
    live = lambda rel: (ROOT / rel).read_text(encoding="utf-8")
    tree = STAGE / "tree"
    out = build(live)
    verify(out, live, tree)
    if "--dry" in sys.argv:
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    (STAGE / "base").mkdir(parents=True)
    bases = {}
    for rel, text in out.items():
        target = tree / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        source = ROOT / rel
        if source.exists():
            raw = source.read_bytes()
            digest = hashlib.sha256(raw).hexdigest()
            bases[rel] = digest
            (STAGE / "base" / digest).write_bytes(raw)
    (STAGE / "stage.json").write_text(json.dumps({"version": 1, "id": "r", "lane": "agent", "title": "", "bases": bases, "deletes": []}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"staged {len(out)} files ({len(bases)} edited, {len(out) - len(bases)} new) at {STAGE}")


if __name__ == "__main__":
    main()
