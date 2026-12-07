#!/usr/bin/env python3
import json, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "p"

HUB = "🌎️hub/"
PUZ = HUB + "🧩️compositions/🧩️puzzle/"
COMP = PUZ + "🧩️component/📦️packages/🦀️rust/"
PLUGIN = PUZ + "📦️packages/🦀️rust/"
ARTIFACTS = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/"
SNAPSHOT = ARTIFACTS + "◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust"
HOST_ADMISSION = ARTIFACTS + "🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️host-admission/📦️packages/🦀️rust"
BRIDGE_2D = ARTIFACTS + "◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🌉️bridge/🦀️.rs"
WASM_3D = ARTIFACTS + "🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/"
BRIDGE_5D = ARTIFACTS + "🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🌉️bridge/"
STORIES = "✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/"
ENGINES = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/"
ENGINES_ENTRY = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"
PREPARATION = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️storybook/🧰️preparation/🕸️engines/"
PROFILE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/"
OWNERS = "📋️build-owners.json"
REGISTRY = STORIES + "🧵️wasm/🟦️.ts"
TESTS = PUZ + "🧪️tests/🌐️browser-modules/"

BROWSER_CFG = 'cfg(all(target_arch = "wasm32", not(target_env = "p2")))'
HOST_CFG = 'cfg(not(all(target_arch = "wasm32", not(target_env = "p2"))))'
GETRANDOM = 'getrandom = { version = "0.3.4", features = ["wasm_js"] }'

MODULES = {
    "3d": {
        "dir": PUZ + "🌐️browser-3d/", "emoji": "🧊", "label": "3D", "base": "semio_puzzle_3d",
        "package": "@semio-tech/puzzle-3d-wasm", "project": "@semio-tech/puzzle-3d-browser",
        "crate": "semio-hub-puzzle-3d-browser", "linked": "semio-s-artifact-puzzle-3d-editor",
        "artifacts": ["🧊️3d"],
    },
    "5d": {
        "dir": PUZ + "🌐️browser-5d/", "emoji": "🖐", "label": "5D", "base": "semio_puzzle_5d",
        "package": "@semio-tech/puzzle-5d-wasm", "project": "@semio-tech/puzzle-5d-browser",
        "crate": "semio-hub-puzzle-5d-browser", "linked": "semio-s-artifact-puzzle-5d-host-admission-tests",
        "artifacts": ["🖐️5d", "🧊️3d"],
    },
}
OWNER = "📦️packages/🦀️rust/"
EXPECTED_EXPORTS = {
    "2d": ["boardComputeEdgeBezier", "boardDistancePointCubic", "boardRayRectEdge", "boardHandlePositionCircle", "boardHandlePositionRectangle", "boardRedrawLayoutSnapshotJson", "puzzle2dParseDslJson", "BoardSession"],
    "3d": ["puzzle3dParseDslJson", "Puzzle3dEnvelopeLoadHandle", "Puzzle3dArtifactVcs"],
    "5d": ["puzzle5dParseDslJson", "Puzzle5dEnvelopeLoadHandle", "Puzzle5dArtifactVcs"],
}


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def roundtrip(text):
    assert dump(json.loads(text)) == text
    return json.loads(text)


def deps_back(depth):
    return "../" * depth


def owner_of(key):
    return MODULES[key]["dir"] + OWNER


def hub_toml(text):
    text = sub(text, '    "🧩️compositions/🧩️puzzle/📦️packages/🦀️rust",\n    "🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust",\n',
               '    "🧩️compositions/🧩️puzzle/🌐️browser-3d/📦️packages/🦀️rust",\n    "🧩️compositions/🧩️puzzle/🌐️browser-5d/📦️packages/🦀️rust",\n    "🧩️compositions/🧩️puzzle/📦️packages/🦀️rust",\n    "🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust",\n')
    lines = text.split("\n")
    at = [i for i, line in enumerate(lines) if line.startswith("semio-s-artifact-puzzle-5d = { path = ")]
    assert len(at) == 1
    lines[at[0] + 1:at[0] + 1] = [
        f'semio-s-artifact-puzzle-2d-snapshot = {{ path = "../{SNAPSHOT}" }}',
        f'semio-s-artifact-puzzle-5d-host-admission-tests = {{ path = "../{HOST_ADMISSION}" }}',
    ]
    return "\n".join(lines)


def component_toml(text):
    old = ('[dependencies]\n'
           'semio-framework-pack = { path = "../../../../../../🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust" }\n'
           'semio-hub-puzzle = { path = "../../../📦️packages/🦀️rust" }\n'
           'semio-plugin = { workspace = true }\n')
    new = (f"[target.'{BROWSER_CFG}'.dependencies]\n"
           f"{GETRANDOM}\n"
           'semio-s-artifact-puzzle-2d-snapshot = { workspace = true }\n\n'
           f"[target.'{HOST_CFG}'.dependencies]\n"
           'semio-framework-pack = { path = "../../../../../../🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust" }\n'
           'semio-hub-puzzle = { path = "../../../📦️packages/🦀️rust" }\n'
           'semio-plugin = { workspace = true }\n')
    return sub(text, old, new)


COMPONENT_RS = '''//! 🧩️ The `puzzle` plugin component: the one cdylib of `semio-hub-puzzle`; its browser module links only the 2D board bridge, the plugin entry point serves every other target.

#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
extern crate semio_s_artifact_puzzle_2d_snapshot as _;

#[cfg(not(all(target_arch = "wasm32", not(target_env = "p2"))))]
semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, semio_hub_puzzle::plugin, semio_hub_puzzle::PuzzleApps);
'''


def module_toml(key):
    m = MODULES[key]
    return f'''[package]
workspace = "../../../../.."
name = "{m["crate"]}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "The {m["label"]} browser module of `puzzle`: the one cdylib wasm-bindgen links for the {m["label"]} bridge, holding no code of its own"

[lints]
workspace = true

[package.metadata.semio]
role = "hub"

[package.metadata.wasm-pack.profile.dev]
wasm-opt = false

[package.metadata.wasm-pack.profile.release]
wasm-opt = false

[package.metadata.wasm-pack.profile.custom]
wasm-opt = false

[lib]
crate-type = ["cdylib"]
path = "../../🦀️.rs"

[dependencies]
{m["linked"]} = {{ workspace = true }}

[target.'{BROWSER_CFG}'.dependencies]
{GETRANDOM}
'''


def module_rs(key):
    m = MODULES[key]
    return f'''//! {m["emoji"]}️ The {m["label"]} browser module of `puzzle`: links the bridge that owns its WebAssembly exports, so Play never links it.

extern crate {m["linked"].replace("-", "_")} as _;
'''


def module_package(key):
    m = MODULES[key]
    b = m["base"]
    return dump({
        "name": m["package"], "version": "0.1.0", "private": True, "type": "module",
        "main": f"./pkg/{b}.js", "module": f"./pkg/{b}.js", "types": f"./pkg/{b}.d.ts",
        "files": [f"pkg/{b}.js", f"pkg/{b}.d.ts", f"pkg/{b}_bg.wasm", f"pkg/{b}_bg.wasm.d.ts"],
        "exports": {
            ".": {"types": f"./pkg/{b}.d.ts", "import": f"./pkg/{b}.js"},
            f"./{b}.js": {"types": f"./pkg/{b}.d.ts", "import": f"./pkg/{b}.js"},
            f"./{b}_bg.wasm": {"types": f"./pkg/{b}_bg.wasm.d.ts", "default": f"./pkg/{b}_bg.wasm"},
        },
        "bundleKind": "library",
        "devDependencies": {"@semio-tech/compiler-syntax-rust-ts": "workspace:*", "@semio-tech/process": "workspace:*"},
    })


def module_project(key, plugin_project):
    m = MODULES[key]
    owner = owner_of(key).rstrip("/")
    b = m["base"]
    icons = plugin_project["namedInputs"]["nativeAssets"]
    return dump({
        "name": m["project"],
        "$schema": "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json",
        "namedInputs": {
            "default": ["{workspaceRoot}/✏️s/🔌️plugins/🧩️puzzle/**/*.rs", "{projectRoot}/**/*", "nativeAssets"],
            "nativeAssets": icons,
        },
        "targets": {
            "wasm": {
                "executor": "repo:script",
                "options": {"cwd": owner, "command": "repo ./📜️script.ts wasm"},
                "outputs": ["{projectRoot}/.🧾️store/wasm.json"],
                "cache": True,
                "metadata": {"semio": {"wasmPackageSourceV1": {
                    "version": 1, "sourceOwner": owner,
                    "compileOutputs": [
                        {"specifier": m["package"], "path": f"{owner}/pkg/{b}.js", "declarations": f"{owner}/pkg/{b}.d.ts"},
                        {"specifier": f"{m['package']}/{b}.js", "path": f"{owner}/pkg/{b}.js", "declarations": f"{owner}/pkg/{b}.d.ts"},
                    ],
                }}},
            },
        },
    })


def script_imports(plugin_script):
    wanted = ["isMainModuleV1", "verifyProducedWasmPackageV1", "scriptCompilerAdmissionControlV1", "buildRepositoryWasmWebV1"]
    lines = {}
    for line in plugin_script.split("\n"):
        for name in wanted:
            if line.startswith("import { " + name + " }"):
                lines[name] = line.replace('from "../../../../../', 'from "../../../../../../')
    assert sorted(lines) == sorted(wanted), lines.keys()
    return [lines[name] for name in wanted]


def module_script(key, plugin_script):
    m = MODULES[key]
    imports = "\n".join(script_imports(plugin_script))
    artifacts = json.dumps(m["artifacts"], ensure_ascii=False)
    b = m["base"]
    emoji = m["emoji"] + "️"
    return f'''#!/usr/bin/env repo
{imports}
import {{ BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain }} from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {{ resolve }} from "node:path";
import {{ existsSync }} from "node:fs";

//#region {emoji}Puzzle{m["label"]}BrowserModule
const GENERATED_ARTIFACTS = {artifacts};

/** {emoji} Produces the {m["label"]} browser module of `puzzle` from its one bridge crate; Play never builds it. */
export class WasmScript extends BundleScript {{
  async run(): Promise<void> {{
    for (const artifact of GENERATED_ARTIFACTS) {{
      const root = resolve(this.repoRoot, "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts", artifact);
      if (!existsSync(resolve(root, "🤖️generated/📇️registry/🦀️.rs"))) {{
        const {{ GenerateScript }} = await import("../../../../../../🧰️framework/📦️packages/🟦️typescript/🕸️graph/🛂️manifest/🏃️execution/🟦️.ts");
        await new GenerateScript(resolve(root, "📦️packages/🦀️rust"), this.repoRoot, this.invocation).run([]);
      }}
    }}
    const previousStack = process.env.RUST_MIN_STACK;
    process.env.RUST_MIN_STACK ??= "8388608";
    try {{
      await buildRepositoryWasmWebV1({{invocation:this.invocation,producer:"browser-module",consume:verifyProducedWasmPackageV1, control: scriptCompilerAdmissionControlV1(this.invocation, "wasm:build", 0),
        rsDir: this.root, componentDir: this.root, logPrefix: "puzzle/browser-{key}", wasmBaseName: "{b}",
        pkg: {{ name: "{m["package"]}", files: ["{b}_bg.wasm", "{b}.js", "{b}.d.ts", "{b}_bg.wasm.d.ts"], main: "{b}.js", module: "{b}.js", types: "{b}.d.ts" }},
      }});
    }} finally {{
      if (previousStack === undefined) delete process.env.RUST_MIN_STACK;
    }}
  }}
}}
//#endregion {emoji}Puzzle{m["label"]}BrowserModule

const router = new ScriptRouter(import.meta.dir).register("wasm", WasmScript);

if (isMainModuleV1(import.meta.url)) {{
  process.env.RUST_MIN_STACK ??= "8388608";
  await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, {{ invocation: original, defaultCommand: "wasm" }}));
}}
'''


def plugin_script_edits(text):
    text = sub(text, 'import { resolveTestLevel } from "', 'import { resolveTestLevel, TEST_LEVEL_BUDGET_MS } from "')
    text = sub(text, 'import { resolve } from "node:path";', 'import { join, resolve } from "node:path";')
    text = sub(text, 'import { runRepositoryCargoTests } from', 'import { runRepositoryTestCommand } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";\nimport { runRepositoryCargoTests } from')
    text = sub(text, '//#endregion 🔖️FixtureLint\n', '''//#endregion 🔖️FixtureLint

/** 🧮️ Runs the module-to-export mapping laws: component manifests, bridge exports, link closures, TypeScript consumers and the Play release job. */
class BrowserModulesScript extends BundleScript {
  async run(): Promise<void> {
    await runRepositoryTestCommand(process.execPath, ["test", join(import.meta.dirname, "../../🧪️tests/🌐️browser-modules/🟦️.ts")], { cwd: this.repoRoot, budgetMs: TEST_LEVEL_BUDGET_MS.quick });
  }
}
''')
    return sub(text, '  .register("test-guest-io", GuestIoScript)\n', '  .register("test-guest-io", GuestIoScript)\n  .register("test-browser-modules", BrowserModulesScript)\n')


def plugin_project_edits(text):
    project = json.loads(text)
    assert dump(project) == text
    inputs = ["default", "^default", "nativeTestSources",
              "{workspaceRoot}/🌎️hub/Cargo.lock", "{workspaceRoot}/🌎️hub/Cargo.toml",
              "{workspaceRoot}/🌎️hub/🧩️compositions/🧩️puzzle/**/*",
              "{workspaceRoot}/✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/**/*",
              "{workspaceRoot}/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/**/*.rs",
              "{workspaceRoot}/✏️s/tsconfig.json", "{workspaceRoot}/🌎️hub/package.json",
              "{workspaceRoot}/" + ENGINES + "📇️catalog.json",
              "{workspaceRoot}/🏢️semio-tech/🎡️play/📋️project.json",
              "{workspaceRoot}/" + PROFILE + "🧬️schema/🔣️.json",
              {"env": "SEMIO_TEST_LEVEL"}]
    targets = {}
    for name, value in project["targets"].items():
        if name == "test-guest-io":
            targets["test-browser-modules"] = {
                "executor": "repo:script",
                "options": {"cwd": "🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust", "command": "repo ./📜️script.ts test-browser-modules"},
                "outputs": [], "cache": True, "inputs": inputs,
            }
        targets[name] = value
    assert "test-browser-modules" in targets
    project["targets"] = targets
    return dump(project)


def tsconfig_edits(text):
    old = '      "@semio-tech/puzzle-wasm": ["../🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/pkg/semio_puzzle.d.ts"]\n'
    new = ('      "@semio-tech/puzzle-3d-wasm": ["../' + owner_of("3d") + 'pkg/semio_puzzle_3d.d.ts"],\n'
           '      "@semio-tech/puzzle-5d-wasm": ["../' + owner_of("5d") + 'pkg/semio_puzzle_5d.d.ts"],\n'
           '      "@semio-tech/puzzle-wasm": ["../🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/pkg/semio_puzzle.d.ts"]\n')
    return sub(text, old, new)


def hub_package_edits(text):
    old = '    "🧩️compositions/🧩️puzzle/📦️packages/🦀️rust",\n'
    return sub(text, old, '    "🧩️compositions/🧩️puzzle/🌐️browser-3d/📦️packages/🦀️rust",\n    "🧩️compositions/🧩️puzzle/🌐️browser-5d/📦️packages/🦀️rust",\n' + old)


def bun_lock_edits(text):
    entry = lambda key: (f'    "{MODULES[key]["dir"][len(HUB):]}{OWNER[:-1]}": {{\n'
                         f'      "name": "{MODULES[key]["package"]}",\n      "version": "0.1.0",\n      "devDependencies": {{\n'
                         '        "@semio-tech/compiler-syntax-rust-ts": "workspace:*",\n        "@semio-tech/process": "workspace:*"\n      }\n    },\n')
    anchor = '    "🧩️compositions/🧩️puzzle/📦️packages/🦀️rust": {\n      "name": "@semio-tech/puzzle-wasm",\n'
    text = sub(text, anchor, entry("3d") + entry("5d") + anchor)
    row = lambda key: (f'    "{MODULES[key]["package"]}": [\n      "{MODULES[key]["package"]}@workspace:{MODULES[key]["dir"][len(HUB):]}{OWNER[:-1]}"\n    ],\n')
    for key, after in (("3d", "@semio-tech/puzzle-3d-ts"), ("5d", "@semio-tech/puzzle-5d-ts")):
        ts_row = re.search(r'    "' + re.escape(after) + r'": \[\n      "[^\n]*"\n    \],\n', text)
        assert ts_row and len(re.findall(r'    "' + re.escape(after) + r'": \[', text)) == 1
        text = text[:ts_row.end()] + row(key) + text[ts_row.end():]
    return text


def catalog_edits(text):
    catalog = roundtrip(text)
    catalog["storybookPackages"] = [
        {"id": "puzzle-" + key, "packageName": MODULES[key]["package"], "sourceOwner": owner_of(key).rstrip("/"), "wasmBaseName": MODULES[key]["base"], "entrypoint": "generated"}
        for key in ("3d", "5d")
    ]
    anchor = [i for i, row in enumerate(catalog["sourcePackages"]) if row["packageName"] == "@semio-tech/puzzle-wasm"]
    assert len(anchor) == 1
    catalog["sourcePackages"][anchor[0] + 1:anchor[0] + 1] = [
        {"sourceOwner": owner_of(key).rstrip("/"), "packageName": MODULES[key]["package"]} for key in ("3d", "5d")
    ]
    return dump(catalog)


ENGINES_OLD_MAP = ('.map(row=>{const request=repositoryWasmPackageRequestV1(productsRoot,{version:1,mode:intent.mode,sourceOwner:row.sourceOwner}),files=Object.freeze([row.wasmBaseName+"_bg.wasm",row.wasmBaseName+".js",row.wasmBaseName+".d.ts",row.wasmBaseName+"_bg.wasm.d.ts"]);'
                   'if(files.some(name=>join(request.path,name).length>256))throw Error("Bounded engine delivery file path required");'
                   'return Object.freeze({id:row.id,packageName:row.packageName,entrypoint:readEntrypointV1(row.entrypoint),sourceOwner:row.sourceOwner,root:request.path,entry:join(request.path,row.wasmBaseName+".js"),files,request});}));')
ENGINES_NEW_MAP = '.map(row=>deliveryV1(productsRoot,intent.mode,row)));'
ENGINES_ANCHOR = '/** 🕸️ The generated bindings a source engine publishes beside its sources'
ENGINES_ADDED = '''/** 📖️ Projects the Storybook-only engine packages, which no Play or renderer facet delivers, so a story loads a dimension module on demand without Play building it. */
export function frameworkOsEngineStorybookDeliveriesV1(productsRoot:string,mode:unknown):readonly FrameworkOsEngineDeliveryV1[]{
  if(!schema.properties.mode.enum.includes(mode as "prototype"|"release"))throw Error("Closed engine delivery mode required");
  return Object.freeze(catalog.storybookPackages.map(row=>deliveryV1(productsRoot,mode as "prototype"|"release",row)));
}

'''
ENGINES_HELPER = '''
function deliveryV1(productsRoot:string,mode:"prototype"|"release",row:Readonly<{id:string;packageName:string;sourceOwner:string;wasmBaseName:string;entrypoint:string}>):FrameworkOsEngineDeliveryV1{const request=repositoryWasmPackageRequestV1(productsRoot,{version:1,mode,sourceOwner:row.sourceOwner}),files=Object.freeze([row.wasmBaseName+"_bg.wasm",row.wasmBaseName+".js",row.wasmBaseName+".d.ts",row.wasmBaseName+"_bg.wasm.d.ts"]);if(files.some(name=>join(request.path,name).length>256))throw Error("Bounded engine delivery file path required");return Object.freeze({id:row.id,packageName:row.packageName,entrypoint:readEntrypointV1(row.entrypoint),sourceOwner:row.sourceOwner,root:request.path,entry:join(request.path,row.wasmBaseName+".js"),files,request});}
'''


def engines_edits(text):
    text = sub(text, ENGINES_OLD_MAP, ENGINES_NEW_MAP)
    text = sub(text, ENGINES_ANCHOR, ENGINES_ADDED + ENGINES_ANCHOR)
    return text.rstrip("\n") + "\n" + ENGINES_HELPER


def engines_entry_edits(text):
    return sub(text, "export { frameworkOsEngineBindingsV1, frameworkOsEngineDeliveriesV1, frameworkOsEnginePackageNameV1, frameworkOsEngineSourceOwnersV1 }",
               "export { frameworkOsEngineBindingsV1, frameworkOsEngineDeliveriesV1, frameworkOsEnginePackageNameV1, frameworkOsEngineSourceOwnersV1, frameworkOsEngineStorybookDeliveriesV1 }")


def coordination_edits(text):
    two = '"@semio-tech/puzzle-wasm"'
    text = sub(text, 'id: "puzzle",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,' + two + '],',
               'id: "puzzle",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,' + two + ',"@semio-tech/puzzle-3d-wasm","@semio-tech/puzzle-5d-wasm"],')
    text = sub(text, 'id: "puzzle/3d",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,' + two + '],', 'id: "puzzle/3d",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-3d-wasm"],')
    return sub(text, 'id: "puzzle/5d",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,' + two + '],', 'id: "puzzle/5d",\n    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-5d-wasm"],')


def main_edits(text):
    text = sub(text, "import { frameworkOsEngineDeliveriesV1 } from", "import { frameworkOsEngineDeliveriesV1, frameworkOsEngineStorybookDeliveriesV1 } from")
    old = 'const engineDeliveries = frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(repoRootPath, "products"), { version: 1, mode: buildMode, facet: "distribution" }).filter(row=>requiredEnginePackages.includes(row.packageName));'
    new = ('const productsRoot = repositoryCachePartitionRootDataV1(repoRootPath, "products");\n'
           '    const engineDeliveries = [...frameworkOsEngineDeliveriesV1(productsRoot, { version: 1, mode: buildMode, facet: "distribution" }), ...frameworkOsEngineStorybookDeliveriesV1(productsRoot, buildMode)].filter(row=>requiredEnginePackages.includes(row.packageName));')
    return sub(text, old, new)


def integrity_edits(text):
    text = sub(text, "import { frameworkOsEngineDeliveriesV1 } from", "import { frameworkOsEngineDeliveriesV1, frameworkOsEngineStorybookDeliveriesV1 } from")
    text = sub(text, '    const deliveries = frameworkOsEngineDeliveriesV1(resolve(root, ".fixture-products"), { version: 1, mode: "prototype", facet: "play" });\n',
               '    const products = resolve(root, ".fixture-products");\n'
               '    const deliveries = row.deliveries === "storybook" ? frameworkOsEngineStorybookDeliveriesV1(products, "prototype") : frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "prototype", facet: "play" });\n')
    return sub(text, '    } else if (row.resolution === "source-refused") {\n',
               '    } else if (row.resolution === "unmanaged") {\n      expect(resolveId(id)).toBeUndefined();\n    } else if (row.resolution === "source-refused") {\n')


def managed_fixture_edits(text):
    fixture = roundtrip(text)
    cases = [{"id": row["id"], "deliveries": "play", **{k: v for k, v in row.items() if k != "id"}} for row in fixture["cases"]]
    cases += [
        {"id": "storybook-3d-root", "deliveries": "storybook", "package": MODULES["3d"]["package"], "suffix": "", "resolution": "managed"},
        {"id": "storybook-5d-root", "deliveries": "storybook", "package": MODULES["5d"]["package"], "suffix": "", "resolution": "managed"},
        {"id": "storybook-3d-undeclared-file", "deliveries": "storybook", "package": MODULES["3d"]["package"], "suffix": "/index", "resolution": "refused"},
        {"id": "play-leaves-3d-unmanaged", "deliveries": "play", "package": MODULES["3d"]["package"], "suffix": "", "resolution": "unmanaged"},
        {"id": "play-leaves-5d-unmanaged", "deliveries": "play", "package": MODULES["5d"]["package"], "suffix": "", "resolution": "unmanaged"},
    ]
    fixture["cases"] = cases
    return dump(fixture)


def preparation_fixture_edits(text):
    cases = roundtrip(text)
    catalog = ["surface", "editor", "puzzle", "puzzle-3d", "puzzle-5d", "cad"]
    cases.append({"scopes": [{"id": "puzzle/3d", "wasmPackages": ["surface", "puzzle-3d"]}], "catalog": catalog, "expected": ["surface", "puzzle-3d"]})
    cases.append({"scopes": [{"id": "puzzle/3d", "wasmPackages": ["surface", "puzzle-3d"]}, {"id": "puzzle/5d", "wasmPackages": ["surface", "puzzle-5d"]}], "catalog": catalog, "expected": ["surface", "puzzle-3d", "puzzle-5d"]})
    cases.append({"scopes": [{"id": "puzzle", "wasmPackages": ["surface", "puzzle", "puzzle-3d", "puzzle-5d"]}], "catalog": catalog, "expected": ["surface", "puzzle", "puzzle-3d", "puzzle-5d"]})
    return dump(cases)


def preparation_test_edits(text):
    old = ' expect(puzzle.some(name=>/cad|layout|flow/u.test(name))).toBe(false);\n'
    new = (old +
           ' expect(storybookEnginePackagesV1(resolve("puzzle/3d"))).toEqual([...common,"@semio-tech/puzzle-3d-wasm"]);\n'
           ' expect(storybookEnginePackagesV1(resolve("puzzle/5d"))).toEqual([...common,"@semio-tech/puzzle-5d-wasm"]);\n'
           ' expect(storybookEnginePackagesV1(resolve("puzzle"))).toEqual([...common,"@semio-tech/puzzle-wasm","@semio-tech/puzzle-3d-wasm","@semio-tech/puzzle-5d-wasm"]);\n'
           ' expect(puzzle).not.toContain("@semio-tech/puzzle-3d-wasm");\n')
    return sub(text, old, new)


def profile_schema_edits(text):
    old = '          "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml"\n        ],'
    assert text.count(old) == 1
    new = ('          "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml",\n'
           '          "' + owner_of("3d") + 'Cargo.toml",\n'
           '          "' + owner_of("5d") + 'Cargo.toml"\n        ],')
    return text.replace(old, new)


def profile_fixture_edits(text):
    fixture = roundtrip(text)
    fixture["manifests"] += [owner_of("3d") + "Cargo.toml", owner_of("5d") + "Cargo.toml"]
    return dump(fixture)


def owners_edits(text):
    anchor = ('    {\n      "name": "@semio-tech/puzzle-plugin",\n      "root": "🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust",\n'
              '      "manifest": "🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📋️project.json",\n      "packages": [\n        "@semio-tech/puzzle-wasm"\n      ]\n    },\n')
    rows = ""
    for key in ("3d", "5d"):
        root = owner_of(key).rstrip("/")
        rows += f'    {{\n      "name": "{MODULES[key]["project"]}",\n      "root": "{root}",\n      "manifest": "{root}/📋️project.json",\n      "packages": [\n        "{MODULES[key]["package"]}"\n      ]\n    }},\n'
    return sub(text, anchor, anchor + rows)


LOADER_REGION = re.compile(r'/\*\* 🧵️ Lazily loads\+inits[^\n]*\ntype Puzzle(\d)dWasmModule = [^\n]*\nlet puzzle\ddWasmModulePromise[^\n]*\nfunction loadPuzzle\ddWasm\(\)[^\n]*\n(?:[^\n]*\n)*?}\n\n')


def story_edits(text, key):
    match = LOADER_REGION.search(text)
    assert match and match.group(1) == key[0], key
    text = text[:match.start()] + text[match.end():]
    text = sub(text, f"const mod = await loadPuzzle{key[0]}dWasm();", f'const mod = await loadPuzzleBrowserModule("{key}");')
    return sub(text, 'import { useCallback, useEffect, useMemo, useState, type ReactElement } from "react";\n',
               'import { loadPuzzleBrowserModule } from "../🧵️wasm/🟦️.ts";\nimport { useCallback, useEffect, useMemo, useState, type ReactElement } from "react";\n')


REGISTRY_TS = '''//#region 🧵️PuzzleBrowserModules
/** 🧵️ One on-demand browser module per Puzzle dimension family: Play loads only `2d`, each story loads exactly the module that owns its exports. */
const MODULES = {
  "2d": () => import("@semio-tech/puzzle-wasm"),
  "3d": () => import("@semio-tech/puzzle-3d-wasm"),
  "5d": () => import("@semio-tech/puzzle-5d-wasm"),
} as const;

export type PuzzleDimensionFamily = keyof typeof MODULES;
export type PuzzleBrowserModule<F extends PuzzleDimensionFamily> = Awaited<ReturnType<(typeof MODULES)[F]>>;

const loading = new Map<PuzzleDimensionFamily, Promise<unknown>>();

/** 🧬️ Imports and initializes the family's wasm module once; a failed load is forgotten so the next call retries. */
export function loadPuzzleBrowserModule<F extends PuzzleDimensionFamily>(family: F): Promise<PuzzleBrowserModule<F>> {
  let pending = loading.get(family);
  if (!pending) {
    pending = MODULES[family]().then(async (module) => {
      await (module as unknown as { readonly default: () => Promise<unknown> }).default();
      return module;
    }).catch((error: unknown) => {
      loading.delete(family);
      throw error;
    });
    loading.set(family, pending);
  }
  return pending as Promise<PuzzleBrowserModule<F>>;
}
//#endregion 🧵️PuzzleBrowserModules
'''

SCHEMA = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "$id": "semio.puzzle.browser-modules/v1",
    "type": "object",
    "additionalProperties": False,
    "required": ["version", "lock", "minimumCut", "stories", "modules"],
    "properties": {
        "version": {"const": 1},
        "lock": {"type": "string", "minLength": 1},
        "minimumCut": {"type": "integer", "minimum": 1},
        "stories": {"type": "array", "minItems": 1, "items": {"type": "object", "additionalProperties": False, "required": ["family", "path", "uses"],
            "properties": {"family": {"enum": ["2d", "3d", "5d"]}, "path": {"type": "string", "minLength": 1}, "uses": {"type": "array", "minItems": 1, "items": {"type": "string"}}}}},
        "modules": {"type": "array", "minItems": 3, "items": {"$ref": "#/definitions/Module"}},
    },
    "definitions": {
        "Module": {
            "type": "object", "additionalProperties": False,
            "required": ["id", "consumer", "package", "project", "wasmBaseName", "sourceOwner", "componentManifest", "crate", "linked", "linkedTable", "hostDependencies", "mount", "bridges", "exports", "inherited", "present", "absent"],
            "properties": {
                "id": {"enum": ["2d", "3d", "5d"]},
                "consumer": {"enum": ["play", "storybook"]},
                "package": {"type": "string", "pattern": "^@semio-tech/puzzle(-[35]d)?-wasm$"},
                "project": {"type": "string", "minLength": 1},
                "wasmBaseName": {"type": "string", "pattern": "^semio_puzzle(_[35]d)?$"},
                "sourceOwner": {"type": "string", "minLength": 1},
                "componentManifest": {"type": "string", "pattern": "Cargo\\.toml$"},
                "crate": {"type": "string", "minLength": 1},
                "linked": {"type": "string", "minLength": 1},
                "linkedTable": {"enum": ["browser-target", "dependencies"]},
                "hostDependencies": {"type": "array", "items": {"type": "string"}},
                "mount": {"type": "object", "additionalProperties": False, "required": ["file", "needle"], "properties": {"file": {"type": "string"}, "needle": {"type": "string"}}},
                "bridges": {"type": "array", "minItems": 1, "items": {"type": "string"}},
                "exports": {"type": "array", "minItems": 1, "uniqueItems": True, "items": {"type": "string"}},
                "inherited": {"type": "array", "items": {"type": "object", "additionalProperties": False, "required": ["name", "source"], "properties": {"name": {"type": "string"}, "source": {"type": "string"}}}},
                "present": {"type": "array", "minItems": 1, "items": {"type": "string"}},
                "absent": {"type": "array", "minItems": 1, "items": {"type": "string"}},
            },
        },
    },
}


def fixture_json():
    host2d = ["semio-framework-pack", "semio-hub-puzzle", "semio-plugin"]
    modules = [
        {"id": "2d", "consumer": "play", "package": "@semio-tech/puzzle-wasm", "project": "@semio-tech/puzzle-plugin", "wasmBaseName": "semio_puzzle",
         "sourceOwner": PLUGIN.rstrip("/"), "componentManifest": COMP + "Cargo.toml", "crate": "semio-hub-puzzle-component",
         "linked": "semio-s-artifact-puzzle-2d-snapshot", "linkedTable": "browser-target", "hostDependencies": host2d,
         "mount": {"file": SNAPSHOT + "/🦀️.rs", "needle": "✏️editor/🌉️wasm/🌉️bridge/🦀️.rs"},
         "bridges": [BRIDGE_2D], "exports": EXPECTED_EXPORTS["2d"],
         "inherited": [{"name": "semioSetRuntimeAssets", "source": "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🦀️.rs"}],
         "present": ["semio-framework-canvas", "semio-s-artifact-puzzle-2d-board-host", "semio-plugin"],
         "absent": ["semio-hub-puzzle", "semio-s-artifact-puzzle-3d", "semio-s-artifact-puzzle-3d-editor", "semio-s-artifact-puzzle-3d-viewer", "semio-s-artifact-puzzle-5d", "semio-s-artifact-puzzle-5d-host-admission-tests", "semio-s-artifact-puzzle-2d-pdf-export", "semio-s-artifact-stdio-pdf", "semio-os-flow-wasm"]},
        {"id": "3d", "consumer": "storybook", "package": MODULES["3d"]["package"], "project": MODULES["3d"]["project"], "wasmBaseName": MODULES["3d"]["base"],
         "sourceOwner": owner_of("3d").rstrip("/"), "componentManifest": owner_of("3d") + "Cargo.toml", "crate": MODULES["3d"]["crate"],
         "linked": MODULES["3d"]["linked"], "linkedTable": "dependencies", "hostDependencies": [],
         "mount": {"file": ARTIFACTS + "🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs", "needle": "🌉️wasm/🦀️.rs"},
         "bridges": [WASM_3D + "🦀️.rs", WASM_3D + "envelope.rs"], "exports": EXPECTED_EXPORTS["3d"], "inherited": [],
         "present": ["semio-s-artifact-puzzle-3d-model", "semio-framework-canvas", "semio-os-flow-wasm"],
         "absent": ["semio-hub-puzzle", "semio-s-artifact-puzzle-2d-snapshot", "semio-s-artifact-puzzle-5d", "semio-s-artifact-puzzle-5d-host-admission-tests"]},
        {"id": "5d", "consumer": "storybook", "package": MODULES["5d"]["package"], "project": MODULES["5d"]["project"], "wasmBaseName": MODULES["5d"]["base"],
         "sourceOwner": owner_of("5d").rstrip("/"), "componentManifest": owner_of("5d") + "Cargo.toml", "crate": MODULES["5d"]["crate"],
         "linked": MODULES["5d"]["linked"], "linkedTable": "dependencies", "hostDependencies": [],
         "mount": {"file": HOST_ADMISSION + "/🪞️mirror/🦀️.rs", "needle": "🌉️wasm/🌉️bridge/🦀️.rs"},
         "bridges": [BRIDGE_5D + "🦀️.rs", BRIDGE_5D + "envelope.rs"], "exports": EXPECTED_EXPORTS["5d"], "inherited": [],
         "present": ["semio-s-artifact-puzzle-5d-host-admission-tests", "semio-s-artifact-puzzle-3d-editor", "semio-framework-canvas"],
         "absent": ["semio-hub-puzzle", "semio-s-artifact-puzzle-2d-snapshot", "semio-s-artifact-puzzle-2d-pdf-export"]},
    ]
    stories = [
        {"family": "2d", "path": STORIES + "🎭️2d-fixtures/🧪️.story.tsx", "uses": ["puzzle2dParseDslJson"]},
        {"family": "3d", "path": STORIES + "🎭️3d-world/🧪️.story.tsx", "uses": ["puzzle3dParseDslJson"]},
        {"family": "5d", "path": STORIES + "🎭️5d-timeline/🧪️.story.tsx", "uses": ["puzzle5dParseDslJson"]},
    ]
    return dump({"version": 1, "lock": HUB + "Cargo.lock", "minimumCut": 400, "stories": stories, "modules": modules})


TEST_TS = r'''import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {parse} from "@iarna/toml";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type Module={id:string;consumer:"play"|"storybook";package:string;project:string;wasmBaseName:string;sourceOwner:string;componentManifest:string;crate:string;linked:string;linkedTable:"browser-target"|"dependencies";hostDependencies:string[];mount:{file:string;needle:string};bridges:string[];exports:string[];inherited:{name:string;source:string}[];present:string[];absent:string[]};
type Row={name:string;version:string;dependencies?:string[]};
type Manifest={package:{name:string};lib:{"crate-type":string[];path:string};dependencies?:Record<string,Record<string,unknown>>;"dev-dependencies"?:Record<string,unknown>;target?:Record<string,{dependencies?:Record<string,unknown>}>;workspace?:{dependencies?:Record<string,{path:string}>}};

const root=resolve(import.meta.dir,"../../../../..");
const modules=fixture.modules as unknown as Module[];
const BROWSER='cfg(all(target_arch = "wasm32", not(target_env = "p2")))',HOST='cfg(not(all(target_arch = "wasm32", not(target_env = "p2"))))';
const text=(path:string)=>readFileSync(join(root,path),"utf8");
const json=(path:string)=>JSON.parse(text(path)) as any;
const camel=(name:string)=>name.replace(/_([a-z0-9])/gu,(_,letter:string)=>letter.toUpperCase());
const both=(source:string)=>{const native=Bun.TOML.parse(source) as any,independent=parse(source) as any;expect(native).toEqual(independent);return native as Manifest;};

/** 🧮️ Reads the exported names by one anchored pattern over the whole source. */
function exportsByPattern(source:string):string[]{
 return [...source.matchAll(/^#\[(?:wasm_bindgen::prelude::)?wasm_bindgen(?:\(([^)]*)\))?\]\s*(?:\/\/\/[^\n]*\n\s*)*pub (fn|struct) (\w+)/gmu)].map(match=>{const alias=/js_name\s*=\s*(\w+)/u.exec(match[1]??"");return alias?alias[1]!:match[2]==="struct"?match[3]!:camel(match[3]!);});
}

/** 🪜️ Reads the same names with a line state machine that shares no code with the pattern reader. */
function exportsByLines(source:string):string[]{
 const names:string[]=[];let pending:string|undefined;
 for(const line of source.split("\n")){
  if(/^#\[(?:wasm_bindgen::prelude::)?wasm_bindgen/u.test(line)){pending=/js_name\s*=\s*(\w+)/u.exec(line)?.[1]??"";continue;}
  if(pending===undefined||line.startsWith("///")||line.trim()==="")continue;
  const declared=/^pub (fn|struct) (\w+)/u.exec(line);
  if(declared)names.push(pending||(declared[1]==="struct"?declared[2]!:camel(declared[2]!)));
  pending=undefined;
 }
 return names;
}

/** 🕸️ Walks the lock graph depth first over the in-process TOML parse. */
function closureByGraph(rows:Row[],start:string):Set<string>{
 const byName=new Map<string,Row[]>();for(const row of rows)byName.set(row.name,[...(byName.get(row.name)??[]),row]);
 const seen=new Set<string>(),stack=[...(byName.get(start)??[])];
 while(stack.length){
  const row=stack.pop()!,key=row.name+" "+row.version;if(seen.has(key))continue;seen.add(key);
  for(const spec of row.dependencies??[]){const [name,version]=spec.split(" "),candidates=byName.get(name!)??[];stack.push(...(version?candidates.filter(candidate=>candidate.version===version):candidates));}
 }
 return new Set([...seen].map(key=>key.split(" ")[0]!));
}

/** 🗃️ Walks the same graph as a recursive SQLite query over the third-party TOML parse. */
function closureBySql(rows:Row[],start:string):Set<string>{
 const db=new Database(":memory:");
 try{
  db.run("create table pkg(name text,version text)");db.run("create table dep(name text,version text,spec text)");
  const addPackage=db.prepare("insert into pkg values(?,?)"),addDependency=db.prepare("insert into dep values(?,?,?)");
  db.transaction(()=>{for(const row of rows){addPackage.run(row.name,row.version);for(const spec of row.dependencies??[])addDependency.run(row.name,row.version,spec);}})();
  const found=db.query(`with recursive reach(name,version) as (
   select name,version from pkg where name=?1
   union
   select p.name,p.version from reach r join dep d on d.name=r.name and d.version=r.version
   join pkg p on p.name=substr(d.spec,1,instr(d.spec||' ',' ')-1)
    and (instr(d.spec,' ')=0 or p.version=substr(substr(d.spec,instr(d.spec,' ')+1),1,instr(substr(d.spec,instr(d.spec,' ')+1)||' ',' ')-1))
  ) select distinct name from reach`).all(start) as {name:string}[];
  return new Set(found.map(row=>row.name));
 }finally{db.close();}
}

const lock=(()=>{const source=text(fixture.lock);return {native:(Bun.TOML.parse(source) as {package:Row[]}).package,independent:(parse(source) as unknown as {package:Row[]}).package};})();
const closure=(start:string)=>{const graph=closureByGraph(lock.native,start),sql=closureBySql(lock.independent,start);expect([...graph].sort(),start).toEqual([...sql].sort());return graph;};
const closures=new Map(modules.map(module=>[module.id,closure(module.linked)]));
const effective=(module:Module)=>[...module.exports,...module.inherited.map(row=>row.name),...modules.filter(other=>other.id!==module.id&&closures.get(module.id)!.has(other.linked)).flatMap(other=>other.exports)];

test("the module fixture matches its schema and names one module per dimension family",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 expect(modules.map(module=>module.id)).toEqual(["2d","3d","5d"]);
 expect(modules.filter(module=>module.consumer==="play").map(module=>module.id)).toEqual(["2d"]);
 expect(new Set(modules.map(module=>module.package)).size).toBe(3);
 expect(new Set(modules.map(module=>module.wasmBaseName)).size).toBe(3);
});

test("each browser component links only its bridge crate and keeps browser entropy",()=>{
 const hub=both(text("🌎️hub/Cargo.toml"));
 for(const module of modules){
  const manifest=both(text(module.componentManifest)),browser=manifest.target?.[BROWSER]?.dependencies??{},host=manifest.target?.[HOST]?.dependencies??{};
  expect(manifest.package.name,module.id).toBe(module.crate);
  expect(manifest.lib["crate-type"],module.id).toEqual(["cdylib"]);
  expect(Object.keys(browser).sort(),module.id).toEqual(module.linkedTable==="browser-target"?["getrandom",module.linked]:["getrandom"]);
  expect((browser.getrandom as {features:string[]}).features,module.id).toContain("wasm_js");
  expect(Object.keys(host).sort(),module.id).toEqual([...module.hostDependencies].sort());
  if(module.linkedTable==="dependencies")expect(Object.keys(manifest.dependencies??{}),module.id).toEqual([module.linked]);
  else expect(Object.keys(manifest.dependencies??{}),module.id).toEqual([]);
  expect((module.linkedTable==="browser-target"?browser:manifest.dependencies!)[module.linked],module.id).toEqual({workspace:true});
  const member=hub.workspace!.dependencies![module.linked]!,linkedManifest=both(text(join("🌎️hub",member.path,"Cargo.toml")).toString());
  expect(linkedManifest.package.name,module.id).toBe(module.linked);
  const source=readFileSync(resolve(root,dirname(module.componentManifest),manifest.lib.path),"utf8"),extern=`extern crate ${module.linked.replaceAll("-","_")} as _;`;
  expect(source,module.id).toContain(extern);
  if(module.linkedTable==="browser-target"){expect(source).toContain('#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]\n'+extern);expect(source).toContain("plugin_exports!");}
  else expect(source).not.toContain("plugin_exports!");
  expect(text(module.mount.file),module.id).toContain(module.mount.needle);
 }
});

test("each bridge source exports exactly the fixture names under two independent readers",()=>{
 for(const module of modules){
  const sources=module.bridges.map(path=>text(path)),byPattern=sources.flatMap(exportsByPattern),byLines=sources.flatMap(exportsByLines);
  expect(byPattern,module.id).toEqual(module.exports);
  expect(byLines,module.id).toEqual(module.exports);
  for(const row of module.inherited)expect(text(row.source),row.name).toContain(`js_name = ${row.name}`);
 }
 const all=modules.flatMap(module=>module.exports);expect(new Set(all).size).toBe(all.length);
});

test("link closures hold only the dimension each module owns and agree under graph and SQL walks",()=>{
 const names=new Set(lock.native.map(row=>row.name));
 for(const module of modules){
  const closureOf=closures.get(module.id)!;
  for(const name of [...module.present,...module.absent])expect(names.has(name),name).toBe(true);
  for(const name of module.present)expect(closureOf.has(name),module.id+" links "+name).toBe(true);
  for(const name of module.absent)expect(closureOf.has(name),module.id+" never links "+name).toBe(false);
  const manifest=both(text(module.componentManifest)),declared=new Set<string>();
  for(const table of [manifest.dependencies,manifest["dev-dependencies"],...Object.values(manifest.target??{}).map(row=>row.dependencies)])for(const name of Object.keys(table??{}))declared.add(name);
  const entry=lock.native.find(row=>row.name===module.crate)!;
  expect([...new Set((entry.dependencies??[]).map(spec=>spec.split(" ")[0]!))].sort(),module.id).toEqual([...declared].sort());
 }
 const play=modules.find(module=>module.consumer==="play")!;
 expect(effective(play).sort()).toEqual([...play.exports,...play.inherited.map(row=>row.name)].sort());
 const world=modules.find(module=>module.id==="5d")!;
 expect(effective(world)).toEqual([...world.exports,...modules.find(module=>module.id==="3d")!.exports]);
 const full=closure("semio-hub-puzzle-component");
 expect(full.size-closures.get(play.id)!.size,"crates cut from the Play link").toBeGreaterThanOrEqual(fixture.minimumCut);
 for(const name of ["semio-hub-puzzle",...modules.filter(module=>module.consumer!=="play").map(module=>module.linked)])expect(full.has(name),"the plugin lane keeps "+name).toBe(true);
});

test("built declaration files match the fixture when a build exists",()=>{
 for(const module of modules){
  const declaration=join(root,module.sourceOwner,"pkg",module.wasmBaseName+".d.ts");
  if(!existsSync(declaration))continue;
  const tree=ts.createSourceFile(declaration,readFileSync(declaration,"utf8"),ts.ScriptTarget.Latest,true),built=new Set<string>();
  for(const statement of tree.statements){
   if((ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement))&&statement.name&&statement.modifiers?.some(row=>row.kind===ts.SyntaxKind.ExportKeyword))built.add(statement.name.text);
  }
  for(const name of effective(module))expect(built.has(name),module.id+" exports "+name).toBe(true);
  for(const other of modules.filter(row=>row.id!==module.id&&!effective(module).includes(row.exports[0]!)))for(const name of other.exports)expect(built.has(name),module.id+" omits "+name).toBe(false);
 }
});

test("TypeScript consumers load the module that owns their exports and only stories load 3D and 5D",()=>{
 const read=(path:string)=>ts.createSourceFile(path,text(path),ts.ScriptTarget.Latest,true);
 const specifiers=new Map<string,string>();
 const visitRegistry=(node:ts.Node):void=>{
  if(ts.isPropertyAssignment(node)&&ts.isArrowFunction(node.initializer)&&ts.isCallExpression(node.initializer.body)&&node.initializer.body.expression.kind===ts.SyntaxKind.ImportKeyword){
   const argument=node.initializer.body.arguments[0];if(argument&&ts.isStringLiteral(argument))specifiers.set(ts.isStringLiteral(node.name)?node.name.text:node.name.getText(),argument.text);
  }
  ts.forEachChild(node,visitRegistry);
 };
 visitRegistry(read("✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🧵️wasm/🟦️.ts"));
 expect(Object.fromEntries(specifiers)).toEqual(Object.fromEntries(modules.map(module=>[module.id,module.package])));
 const everyExport=new Set(modules.flatMap(module=>module.exports));
 for(const story of fixture.stories){
  const module=modules.find(row=>row.id===story.family)!,tree=read(story.path),families:string[]=[],used=new Set<string>(),literals:string[]=[];
  const visit=(node:ts.Node):void=>{
   if(ts.isCallExpression(node)&&node.expression.getText(tree)==="loadPuzzleBrowserModule"&&node.arguments[0]&&ts.isStringLiteral(node.arguments[0]))families.push(node.arguments[0].text);
   if(ts.isPropertyAccessExpression(node)&&everyExport.has(node.name.text))used.add(node.name.text);
   if(ts.isStringLiteral(node)&&/@semio-tech\/puzzle(-[35]d)?-wasm/u.test(node.text))literals.push(node.text);
   ts.forEachChild(node,visit);
  };
  visit(tree);
  expect(new Set(families),story.path).toEqual(new Set([story.family]));
  expect([...used].sort(),story.path).toEqual([...story.uses].sort());
  for(const name of used)expect(effective(module),story.path+" uses "+name).toContain(name);
  expect(literals,story.path).toEqual([]);
 }
 const allowed=new Set(["✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🧵️wasm/🟦️.ts"]),skipped=new Set(["node_modules","pkg","target","dist","🗑️generated","🤖️generated","storybook-static"]);
 const walk=(directory:string):string[]=>readdirSync(join(root,directory),{withFileTypes:true}).flatMap(entry=>skipped.has(entry.name)||entry.name.startsWith(".")?[]:entry.isDirectory()?walk(directory+"/"+entry.name):/\.(ts|tsx)$/u.test(entry.name)?[directory+"/"+entry.name]:[]);
 for(const path of [...walk("🏢️semio-tech/🎡️play"),...walk("✏️s/🔌️plugins/🧩️puzzle")]){
  if(allowed.has(path))continue;
  expect(text(path),path).not.toMatch(/@semio-tech\/puzzle-[35]d-wasm/u);
 }
});

test("the release builds only the module Play loads and Storybook delivers the others",()=>{
 const catalog=json("@ENGINES@📇️catalog.json") as {packages:{packageName:string;sourceOwner:string;wasmBaseName:string}[];storybookPackages:{packageName:string;sourceOwner:string;wasmBaseName:string}[];sourcePackages:{packageName:string;sourceOwner:string}[]};
 const jobs:{id:string;root:string;command:string[]}[]=[],collect=(node:unknown):void=>{
  if(Array.isArray(node))node.forEach(collect);else if(node&&typeof node==="object"){const row=node as Record<string,unknown>;if(typeof row.id==="string"&&typeof row.root==="string"&&Array.isArray(row.command))jobs.push(row as {id:string;root:string;command:string[]});Object.values(row).forEach(collect);}
 };
 collect(json("🏢️semio-tech/🎡️play/📋️project.json"));
 const roots=jobs.filter(job=>job.command.at(-1)==="wasm").map(job=>job.root);
 const hubPackage=json("🌎️hub/package.json") as {workspaces:string[]};
 const config=json("✏️s/tsconfig.json") as {compilerOptions:{paths:Record<string,string[]>}};
 const lean=(()=>{const found:string[][]=[],walkJson=(node:unknown):void=>{if(Array.isArray(node))node.forEach(walkJson);else if(node&&typeof node==="object")for(const [key,value] of Object.entries(node)){if(key==="browserLeanManifests")found.push(value as string[]);else walkJson(value);}};walkJson(json("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json"));return found.flat();})();
 for(const module of modules){
  expect(catalog.sourcePackages.filter(row=>row.sourceOwner===module.sourceOwner).map(row=>row.packageName),module.id).toEqual([module.package]);
  const delivered=module.consumer==="play"?catalog.packages:catalog.storybookPackages,excluded=module.consumer==="play"?catalog.storybookPackages:catalog.packages;
  expect(delivered.find(row=>row.packageName===module.package),module.id).toMatchObject({sourceOwner:module.sourceOwner,wasmBaseName:module.wasmBaseName});
  expect(excluded.some(row=>row.packageName===module.package),module.id).toBe(false);
  expect(roots.includes(module.sourceOwner),module.id+" release job").toBe(module.consumer==="play");
  expect(jobs.filter(job=>job.id.startsWith("puzzle")).every(job=>job.root===modules[0]!.sourceOwner),module.id).toBe(true);
  const project=json(module.sourceOwner+"/📋️project.json"),pack=json(module.sourceOwner+"/package.json");
  expect(project.name,module.id).toBe(module.project);
  expect(project.targets.wasm.options.command,module.id).toBe("repo ./📜️script.ts wasm");
  expect(project.targets.wasm.metadata.semio.wasmPackageSourceV1.sourceOwner,module.id).toBe(module.sourceOwner);
  expect(pack.name,module.id).toBe(module.package);
  expect(pack.main,module.id).toBe(`./pkg/${module.wasmBaseName}.js`);
  expect(config.compilerOptions.paths[module.package],module.id).toEqual([`../${module.sourceOwner}/pkg/${module.wasmBaseName}.d.ts`]);
  expect(hubPackage.workspaces,module.id).toContain(module.sourceOwner.slice("🌎️hub/".length));
  expect(lean,module.id).toContain(module.componentManifest);
  const script=join(root,module.sourceOwner,"📜️script.ts"),tree=ts.createSourceFile(script,readFileSync(script,"utf8"),ts.ScriptTarget.Latest,true),literals:Record<string,string>={};
  const visit=(node:ts.Node):void=>{
   if(ts.isCallExpression(node)&&node.expression.getText(tree)==="buildRepositoryWasmWebV1"&&ts.isObjectLiteralExpression(node.arguments[0]!)){
    for(const property of (node.arguments[0] as ts.ObjectLiteralExpression).properties){
     if(!ts.isPropertyAssignment(property))continue;
     if(property.name.getText(tree)==="wasmBaseName"&&ts.isStringLiteral(property.initializer))literals.wasmBaseName=property.initializer.text;
     if(property.name.getText(tree)==="pkg"&&ts.isObjectLiteralExpression(property.initializer))for(const inner of property.initializer.properties)if(ts.isPropertyAssignment(inner)&&inner.name.getText(tree)==="name"&&ts.isStringLiteral(inner.initializer))literals.name=inner.initializer.text;
    }
   }
   ts.forEachChild(node,visit);
  };
  visit(tree);
  expect(literals,module.id).toEqual({wasmBaseName:module.wasmBaseName,name:module.package});
 }
 expect(roots.filter(path=>modules.some(module=>module.sourceOwner===path))).toEqual([modules[0]!.sourceOwner]);
});
'''


def build(read):
    out = {}
    plugin_project = json.loads(read(PLUGIN + "📋️project.json"))
    plugin_script = read(PLUGIN + "📜️script.ts")
    out[HUB + "Cargo.toml"] = hub_toml(read(HUB + "Cargo.toml"))
    out[HUB + "package.json"] = hub_package_edits(read(HUB + "package.json"))
    out[HUB + "bun.lock"] = bun_lock_edits(read(HUB + "bun.lock"))
    out[COMP + "Cargo.toml"] = component_toml(read(COMP + "Cargo.toml"))
    out[PUZ + "🧩️component/🦀️.rs"] = COMPONENT_RS
    out[PLUGIN + "📜️script.ts"] = plugin_script_edits(plugin_script)
    out[PLUGIN + "📋️project.json"] = plugin_project_edits(read(PLUGIN + "📋️project.json"))
    for key in MODULES:
        out[MODULES[key]["dir"] + "🦀️.rs"] = module_rs(key)
        out[owner_of(key) + "Cargo.toml"] = module_toml(key)
        out[owner_of(key) + "package.json"] = module_package(key)
        out[owner_of(key) + "📋️project.json"] = module_project(key, plugin_project)
        out[owner_of(key) + "📜️script.ts"] = module_script(key, plugin_script)
    out["✏️s/tsconfig.json"] = tsconfig_edits(read("✏️s/tsconfig.json"))
    out[ENGINES + "📇️catalog.json"] = catalog_edits(read(ENGINES + "📇️catalog.json"))
    out[ENGINES + "🟦️.ts"] = engines_edits(read(ENGINES + "🟦️.ts"))
    out[ENGINES_ENTRY] = engines_entry_edits(read(ENGINES_ENTRY))
    out[".storybook/📖️stories/🧭️coordination/🟦️.ts"] = coordination_edits(read(".storybook/📖️stories/🧭️coordination/🟦️.ts"))
    out[".storybook/main.ts"] = main_edits(read(".storybook/main.ts"))
    out[".storybook/🧪️tests/🧪️catalog-integrity/🟦️.ts"] = integrity_edits(read(".storybook/🧪️tests/🧪️catalog-integrity/🟦️.ts"))
    out[".storybook/🧪️tests/🧫️fixtures/🕸️managed-wasm/🔣️.json"] = managed_fixture_edits(read(".storybook/🧪️tests/🧫️fixtures/🕸️managed-wasm/🔣️.json"))
    out[PREPARATION + "🧪️tests/🔣️.json"] = preparation_fixture_edits(read(PREPARATION + "🧪️tests/🔣️.json"))
    out[PREPARATION + "🧪️tests/🟦️.ts"] = preparation_test_edits(read(PREPARATION + "🧪️tests/🟦️.ts"))
    out[PROFILE + "🧬️schema/🔣️.json"] = profile_schema_edits(read(PROFILE + "🧬️schema/🔣️.json"))
    out[PROFILE + "🧪️tests/🌐️browser-lean/🔣️.json"] = profile_fixture_edits(read(PROFILE + "🧪️tests/🌐️browser-lean/🔣️.json"))
    out[OWNERS] = owners_edits(read(OWNERS))
    out[REGISTRY] = REGISTRY_TS
    for key, story in (("2d", "🎭️2d-fixtures"), ("3d", "🎭️3d-world"), ("5d", "🎭️5d-timeline")):
        out[STORIES + story + "/🧪️.story.tsx"] = story_edits(read(STORIES + story + "/🧪️.story.tsx"), key)
    out[TESTS + "🟦️.ts"] = TEST_TS.replace("@ENGINES@", ENGINES)
    out[TESTS + "🔣️.json"] = fixture_json()
    out[TESTS + "🧬️schema/🔣️.json"] = dump(SCHEMA)
    return out


def verify(out):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 245, (len(str(STAGE / "tree" / rel)), rel)
    for rel in out:
        if rel.endswith((".rs",)):
            assert out[rel].count("{") == out[rel].count("}"), rel
    fixture = json.loads(out[TESTS + "🔣️.json"])
    for module in fixture["modules"]:
        for path in [module["componentManifest"], module["mount"]["file"], *module["bridges"], *[row["source"] for row in module["inherited"]]]:
            assert (ROOT / path).exists() or path in out, path
        sources = [(ROOT / path).read_text(encoding="utf-8") for path in module["bridges"]]
        found = []
        for source in sources:
            for match in re.finditer(r'^#\[(?:wasm_bindgen::prelude::)?wasm_bindgen(?:\(([^)]*)\))?\]\s*(?:///[^\n]*\n\s*)*pub (fn|struct) (\w+)', source, re.M):
                alias = re.search(r'js_name\s*=\s*(\w+)', match.group(1) or "")
                camel = re.sub(r'_([a-z0-9])', lambda m: m.group(1).upper(), match.group(3))
                found.append(alias.group(1) if alias else match.group(3) if match.group(2) == "struct" else camel)
        assert found == module["exports"], (module["id"], found)
        assert module["exports"] == EXPECTED_EXPORTS[module["id"]]
    for story in fixture["stories"]:
        assert (ROOT / story["path"]).exists(), story["path"]
    for key, module in MODULES.items():
        directory = ROOT / owner_of(key)
        manifest = out[owner_of(key) + "Cargo.toml"]
        assert (directory / "../../../../..").resolve() == (ROOT / HUB).resolve()
        assert (directory / "../../../../.." / "Cargo.toml").resolve().exists()
        assert (ROOT / module["dir"]).parent == ROOT / PUZ.rstrip("/")
        hub = out[HUB + "Cargo.toml"]
        assert f'semio-s-artifact-puzzle' in hub
        for match in re.finditer(r'^\S+ = \{ path = "\.\./([^"]+)" \}$', hub, re.M):
            if "semio-s-artifact-puzzle-2d-snapshot" in match.group(0) or "host-admission-tests" in match.group(0):
                assert (ROOT / match.group(1) / "Cargo.toml").exists(), match.group(1)
        script = out[owner_of(key) + "📜️script.ts"]
        for spec in re.findall(r'from "(\.\./[^"]+)"|import\("(\.\./[^"]+)"\)', script):
            spec = spec[0] or spec[1]
            assert Path(os.path.normpath(directory / spec)).exists(), spec
        schema_path = json.loads(out[owner_of(key) + "📋️project.json"])["$schema"]
        assert Path(os.path.normpath(directory / schema_path)).exists(), schema_path
        assert module["linked"].replace("-", "_") in out[module["dir"] + "🦀️.rs"]
        assert manifest.count("[target.") == 1 and "wasm_js" in manifest
    component = out[COMP + "Cargo.toml"]
    for match in re.finditer(r'path = "(\.\./[^"]+)"', component):
        assert (ROOT / COMP / match.group(1) / "Cargo.toml").exists() or (ROOT / COMP / match.group(1)).exists(), match.group(1)
    emojis = set()
    for key, module in MODULES.items():
        doc = out[module["dir"] + "🦀️.rs"].split(" ", 1)[1].split(" ", 1)[0]
        assert doc not in emojis
        emojis.add(doc)
        assert not (ROOT / module["dir"]).exists(), module["dir"]
    assert len(re.findall(r"\n", out[REGISTRY])) < 60


def checkout_list(out):
    return [rel for rel in out if (ROOT / rel).exists()]


def main():
    dry = "--dry" in sys.argv
    if dry:
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        verify(out)
        print(f"dry run ok: {len(out)} files, {len(checkout_list(out))} edited, longest {max(len(str(STAGE / 'tree' / rel)) for rel in out)}")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    existing = checkout_list(build(lambda rel: (ROOT / rel).read_text(encoding="utf-8")))
    subprocess.run(["repo", "land", "checkout", str(STAGE), *existing], cwd=ROOT, check=True)
    out = build(lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8"))
    verify(out)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
