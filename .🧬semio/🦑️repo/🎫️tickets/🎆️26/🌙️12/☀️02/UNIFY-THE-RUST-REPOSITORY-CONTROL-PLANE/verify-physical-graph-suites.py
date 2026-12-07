"""🧪 Run maintained Graph suites from readable, unchanged physical Source and pinned local dependencies."""

from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
origin = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
checkout = Path(os.environ.get("SEMIO_PROOF_HELD_SOURCE",origin)).resolve(strict=True)
def logical(path):
    return path.relative_to(origin if path.is_relative_to(ticket) else checkout)
generated = ticket / "🗑️generated"
volume, bun, dependencies = map(Path, sys.argv[1:4])
mode = sys.argv[4] if len(sys.argv)>4 else "test"
captured_mode = mode in ("current-capture","fresh-owner")
public_mode = captured_mode or mode=="current-public"
graph = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph"
entries = [
    graph / "🚪️admission/📇️registry/🧪️tests/🟦️.ts",
    graph / "🕰️generations/📖️documents/🧪️tests/🎟️original/🟦️.ts",
]
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*(?:/\*[^*]*\*/\s*)*)?|\brequire\(\s*|\bcreateRequire\(import\.meta\.url\)\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
local_links=volume/"authorize-source/node_modules"
reference_root=local_links.parent
module_pattern=re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*(?:/\*[^*]*\*/\s*)*)?|\brequire\(\s*)["'](@semio-tech/[^"'\r\n]+)["']""")

def local_export(specifier):
    scope,name,*rest=specifier.split("/")
    linked=local_links/scope/name
    if not linked.exists():
        return None
    package=checkout/linked.resolve().relative_to(reference_root)
    manifest=json.loads((package/"package.json").read_bytes())
    assert manifest["name"]==scope+"/"+name
    subpath="./"+"/".join(rest) if rest else "."
    exports=manifest.get("exports")
    owned=exports.get(subpath) if isinstance(exports,dict) and any(key.startswith(".") for key in exports) else exports
    while isinstance(owned,dict):
        owned=next((owned[key] for key in ("types","import","default","bun","node") if key in owned),None)
    if not isinstance(owned,str):
        owned=manifest.get("types") or manifest.get("module") or manifest.get("main") if not rest else None
    return (linked.relative_to(local_links),package,package/owned if isinstance(owned,str) else None)

extra=[]
if public_mode:
    entries=[ticket/("verify-public-authored-owner.ts" if mode=="fresh-owner" else "verify-public-catalogue.ts")]
    library=graph.parent.parent
    launcher=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
    declaration=json.loads(launcher.read_bytes())
    extra=[ticket/"current-catalogue-fixture-door.ts",launcher,checkout/declaration["implementation"]["entries"]["build"]["script"]]
    if mode=="fresh-owner":
        extra.extend((ticket/"authored-owner-fixture-door.ts",ticket/"retire-authored-fixture-hosts.mjs",library/"🏗️build/⌨️command/🧰️utility/🟦️.ts"))
        coordinates=graph/"📥️inference/📍️coordinates/📋️paths/🟨️.mjs"
        query="import * as c from "+json.dumps(coordinates.as_uri())+";console.log(JSON.stringify(Object.entries(c).filter(([k])=>/^TARGET_.*_SCHEMA$/.test(k)).map(([,v])=>v)))"
        extra.extend(library/name for name in json.loads(subprocess.check_output([bun,"-e",query])))
        watcher_pin=library/"🏗️build/🏡️resident/🔭️watch/🦀️rust/🔣️.json"
        extra.append(watcher_pin)
        extra.extend(watcher_pin.parent/row["source"] for row in json.loads(watcher_pin.read_bytes())["sources"])
        bun_scopes=[checkout,*(path for path in checkout.iterdir() if (path/"package.json").is_file() and (path/"bun.lock").is_file())]
        for scope in bun_scopes:
            manifest=json.loads((scope/"package.json").read_bytes())
            extra.extend((scope/"package.json",scope/"bun.lock"))
            extra.extend(scope/name for name in manifest.get("patchedDependencies",{}).values())
            extra.extend(scope/name/"package.json" for name in manifest["workspaces"])
        nx_arguments=library/"⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema"
        extra.extend(nx_arguments/name for name in ("🔣️executor.json","📥️native-caller.json","📥️source.json"))
        precision_input=library/"🏗️build/📥️inputs/🎯️precision/🔣️.json"
        extra.append(precision_input)
        command=graph.parent/"⌨️command"
        selection=json.loads((command/"🧭️selection/🧬️schema/🔣️.json").read_bytes())
        extra.append(command/selection["properties"]["kernels"]["const"]["runtime"])
    if os.environ.get("SEMIO_PROOF_SEMIO_RESET")=="1":
        extra.extend([ticket/"public-semio-reset.json",graph.parent/"🧬️schema/🗑️reset.json"])
        command=graph.parent/"⌨️command"
        selection=json.loads((command/"🧭️selection/🧬️schema/🔣️.json").read_bytes())
        extra.append(command/selection["properties"]["kernels"]["const"]["runtime"])
    if os.environ.get("SEMIO_PROOF_DASHBOARD_FLEET_REFUSAL")=="1":
        extra.append(ticket/"dashboard-fleet-refusal.py")
    if os.environ.get("SEMIO_PROOF_NATIVE_CURRENT_PROJECT_INGRESS")=="1":
        extra.append(ticket/"public-current-project.json")
    if os.environ.get("SEMIO_PROOF_NATIVE_GRAPH_STREAM_CANCEL")=="1":
        extra.append(ticket/"verify-public-current-graph-pipe.py")
    if os.environ.get("SEMIO_PROOF_NATIVE_CURRENT_STDERR")=="1":
        extra.extend((ticket/"verify-public-catalogue-stderr.py",ticket/"public-catalogue-stderr.json"))
    extra.append(launcher.parent.parent/"📦️workspaces/🧬️schema/🔣️.json")
    extra += [library/name for name in (
        "🧪️testing/🧫️private-repository/🟦️.ts","🏗️build/⌨️command/🔎️graph-query/🟦️.ts",
        "🏗️build/⌨️command/📥️context/🟦️.ts","🏗️build/🕸️graph/🕰️host/🟦️.ts",
        "🏗️build/🔧️tools/🧶️nx/🚀️launch/🟦️.ts",
        "🏗️build/⌨️command/🔎️graph-query/🚪️current/🟦️.ts",
        "🏗️build/🚀️bootstrap/📦️parsers/package.json",
        "🏗️build/🕸️graph/🕰️generations/🧪️tests/🏃️world/🟦️.ts","🏗️build/🕸️graph/🚪️admission/🟦️.ts",
        "🕸️dependencies/🧭️direction/🚀️bootstrap/🟨️.cjs","🕸️dependencies/🧭️direction/🏗️construction/🟨️.cjs",
        "🗂️workspaces/🟦️bun/🟦️.ts","🗂️workspaces/📦️payload/🟦️.ts")]
    if os.environ.get("SEMIO_PROOF_NATIVE_CURRENT_PREFLIGHT")=="1":
        aggregate=checkout/library/"⚡️caching/🗂️suites/🧮️aggregate/🧬️schema/🔣️.json"
        contract=json.loads(aggregate.read_bytes())["$defs"]
        extra.extend(checkout/contract["Policy"]["const"][key] for key in ("manifest","cacheTable","buildTable"))
        extra.append(checkout/contract["NativeObservation"]["const"]["physicalSuiteSchema"])
    if captured_mode:
        zero_touch=library/"🏗️build/📥️source/🛗️zero-touch/🗂️closures/🔣️.json"
        extra.append(zero_touch)
        extra.extend(checkout/row["entry"] for row in json.loads(zero_touch.read_bytes())["closures"])
        authorizer=library/"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json"
        declared=json.loads(authorizer.read_bytes())["$defs"]
        extra.extend(checkout/name for group,key in (("RuntimeDataCompanions","paths"),("ComputedImportSites","roots"))
                     for entry in declared[group]["const"] for name in entry[key])
    extra += [checkout/row["path"] for row in json.loads((ticket/"native-capture-observed.json").read_bytes())["raw"]]
    extra += [checkout/path for path in json.loads((generated/"physical-graph-conformance-roster.json").read_bytes())]
    extra += [checkout/name for name in ("📋️build-owners.json","bun.lock","Cargo.toml","rust-toolchain.toml","nx.json",".storybook/📖️stories/🧭️coordination/🟦️.ts")]
if mode == "operation-requirements":
    entries=[graph.parent/"⚙️operations/🧪️tests/📦️requirements.test.ts"]
if mode == "limits-inventory":
    entries = [graph.parent / "🚧️limits/📁️inventory/🧪️tests/🟦️.ts"]
    extra.append(entries[0].parent/"🐍️.py")
if mode == "snapshot-lane":
    entries = [graph.parent / "📸️snapshot/🧪️tests/🟦️.ts"]
if mode == "snapshot-copy":
    entries = [graph.parent / "📸️snapshot/🧪️tests/📋️copy/🟦️.ts"]
if mode == "seal-cancel":
    entries = [checkout / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/seal-cancellation.test.ts"]
if mode == "stable-tree":
    entries = [checkout / "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧪️tests/📸️snapshot/🟦️.ts"]
if mode == "source-digests":
    extra += [checkout/row["path"] for row in json.loads((ticket/"native-capture-observed.json").read_bytes())["raw"]]
    extra += [checkout/path for path in json.loads((generated/"physical-graph-conformance-roster.json").read_bytes())]
    entries = [graph.parent / "📥️source/🔬️observation/🧪️tests/🟦️.ts",graph.parent / "🔧️tools/🐙️semio/📥️cache-inputs/🧪️tests/🟦️.ts"]
if mode == "source-materialization":
    entries = [graph.parent / "📥️source/🔏️closure/🧱️materialization/🧪️tests/🟦️.ts"]
if mode == "affected-arguments":
    extra += [checkout/row["path"] for row in json.loads((ticket/"native-capture-observed.json").read_bytes())["raw"]]
    extra += [checkout/path for path in json.loads((generated/"physical-graph-conformance-roster.json").read_bytes())]
    extra.extend([checkout/"📋️build-owners.json",checkout/"bun.lock",checkout/"nx.json"])
    entries = [graph.parent / "🧮️task-model/🗓️dry-run/🧪️tests/🟦️.ts", graph.parent / "⚙️operations/🧪️tests/🟦️.ts"]
if mode == "disk-laws":
    entries = [graph.parent / "🌡️host-capacity/💽️disk/🧪️tests/🟦️.ts"]
    extra.append(entries[0].with_name("🧫️deferred-dedupe.json"))
if mode == "native-graph-routes":
    entries = [graph.parent / "⌨️command/🧭️selection/🧪️tests/🟦️.ts"]
if mode == "reset-writer":
    entries = [graph / "🕰️generations/🧪️tests/👯️multiwriter/reset.test.ts"]
if mode == "current-laws":
    process = checkout / "🧰️framework/🔨️modules/🏃️process"
    entries = [
        graph / "🕰️generations/🔌️load/🧪️tests/🔒️current-never-builds/🟦️.ts",
        process / "🏗️build/📜️run-record/🧵️tee/🧪️tests/🟦️.ts",
        process / "🏗️build/📤️output/🧪️tests/🟦️.ts",
    ]
    extra.append(entries[2].with_name("🐍️.py"))
    extra += [graph / "🕰️generations" / path for path in ("🧪️tests/🐍️.py","🧵️edge-reads/🧪️tests/🐍️oracle/🐍️.py")]
    extra += [checkout/row["path"] for row in json.loads((ticket/"native-capture-observed.json").read_bytes())["raw"]]
    extra += [checkout/path for path in json.loads((generated/"physical-graph-conformance-roster.json").read_bytes())]
if mode == "stage-run":
    stage_tests=graph.parent/"🚉️land/🎭️stage-run/🧪️tests"
    entries=[stage_tests/"🟦️.ts"]
    extra.extend(stage_tests/name for name in ("🐍️overlay-path.py","overlay-writer.json","overlay-writer.py","test-verdicts.json","incomplete-diagnostics.json"))
if mode == "cargo-capacity":
    process=checkout/"🧰️framework/🔨️modules/🏃️process/🏗️build"
    entries=[process/"🌡️host-capacity/🧪️tests/🦀️cargo-grant/🟦️.ts",process/"🎟️capacity/🧮️units/🧪️tests/🟦️.ts"]
    extra.append(checkout/"rust-toolchain.toml")
    shims=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🚪️shims"
    extra.extend(shims/name for name in ("cargo","cargo.cmd"))
if mode == "typecheck":
    entries += [
        graph.parent / "🚉️land/🎭️stage-run/🧪️tests/🟦️.ts",
        graph / "🕰️generations/📖️documents/🧪️tests/project-scope.test.ts",
        graph / "🔎️queries/🟦️.ts",
        graph.parent / "⌨️command/🔎️graph-query/🟦️.ts",
        graph.parent / "🌡️host-capacity/💽️disk/🧪️tests/🟦️.ts",
        graph / "🔍️projection/👓️reader/🟦️.ts",
        graph / "🕰️host/🟦️.ts",
        graph / "📥️inference/♻️revision/📋️roster/📌️capture/🟦️.ts",
        graph.parent / "📥️source/🔏️closure/🚪️command/🟦️.ts",
    ]
if mode == "typecheck" and os.environ.get("SEMIO_PROOF_CONTROL_PLANE_TYPES") == "1":
    entries = [graph.parent / name for name in (
        "🚉️land/🎭️stage-run/🧪️tests/🟦️.ts",
        "🚉️land/🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts",
        "🌐️remote-execution/🚀️offload/🧪️tests/⏱️timeouts/🟦️.ts",
        "🌐️remote-execution/🚀️offload/🧪️tests/⏱️timeouts/offer-budget.test.ts",
        "🧮️task-model/🗓️dry-run/🧪️tests/🟦️.ts",
        "⌨️command/🧭️selection/🧪️tests/🟦️.ts",
        "🕸️graph/🦀️rust/📥️intent/🧪️tests/🟦️.ts",
    )]
if mode == "typecheck" and os.environ.get("SEMIO_PROOF_CARGO_INSPECTION_TYPES") == "1":
    library = graph.parent.parent
    entries = [
        library / "🏃️process/🦀️cargo/🚪️launcher/🟦️.ts",
        library / "🏃️process/🦀️cargo/🚪️launcher/📥️request/🔍️inspection/🧪️tests/🟦️.ts",
        graph.parent / "🌡️host-capacity/🟦️.ts",
        graph.parent / "🌡️host-capacity/🧪️tests/🟦️.ts",
    ]
with ExitStack() as cleanup:
    root=Path(cleanup.enter_context(tempfile.TemporaryDirectory(prefix="graph-suites-",dir=volume)))
    module_root=root/"node_modules"
    module_root.mkdir()
    for package in dependencies.resolve(strict=True).iterdir():
        if package.name!="node_modules":
            (module_root/package.name).symlink_to(package,target_is_directory=package.is_dir())
    if os.environ.get("SEMIO_PROOF_SEMIO_RESET")=="1" or os.environ.get("SEMIO_PROOF_DASHBOARD_FLEET_REFUSAL")=="1":
        registered=(checkout/"node_modules").resolve(strict=True)
        lock=json.loads((checkout/"bun.lock").read_bytes())["packages"]
        for name in ("playwright", "playwright-core"):
            package=(registered/name).resolve(strict=True)
            manifest=json.loads((package/"package.json").read_bytes())
            if manifest["name"]!=name or name+"@"+manifest["version"]!=lock[name][0]:
                raise ValueError("Registered public fixture dependency differs from lock: "+name)
            target=module_root/name
            if not target.exists(): target.symlink_to(package,target_is_directory=True)
    (module_root/"@semio-tech").mkdir()
    for name in ("package.json", "📋️project.json"):
        shutil.copyfile(checkout / name, root / name)
    queue = [*entries,*extra, *(path for entry in entries for path in entry.parent.glob("*.json"))]
    files = {}
    authority=set()
    while queue:
        path = queue.pop().resolve()
        name = logical(path)
        if str(name) in files:
            continue
        lock_bytes = None
        if checkout != origin and name == Path("bun.lock") and not path.is_file():
            if (checkout/"package.json").read_bytes() != (origin/"package.json").read_bytes():
                raise ValueError("Held and installed Bun workspace declarations differ")
            path = origin/name
            lock_bytes = path.read_bytes()
            lock_digest = hashlib.sha256(lock_bytes).hexdigest()
            if dependencies.parent.name != "test-deps-"+lock_digest[:10]:
                raise ValueError("Fixture dependencies must match the installed Bun lock")
            print("Fixture dependency lock from installed checkout:",lock_digest,flush=True)
        if not path.is_file():
            continue
        target = root / name
        assert len(str(target)) <= 256, target
        data = lock_bytes if lock_bytes is not None else path.read_bytes()
        files[str(name)] = hashlib.sha256(data).hexdigest()
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        if mode=="cargo-capacity" and path.parent==shims:
            target.chmod(path.stat().st_mode & 0o777)
        if captured_mode and (path.is_relative_to(checkout) or path.is_relative_to(ticket)):
            for parent in path.parents:
                if parent in (checkout,ticket,origin) or parent in authority:
                    break
                authority.add(parent)
                for declaration in ("📋️project.json","project.json","package.json"):
                    manifest=parent/declaration
                    if manifest.is_file():queue.append(manifest)
        if mode == "typecheck" and path.suffix in (".mjs", ".cjs"):
            declaration=path.with_suffix(".d.mts" if path.suffix==".mjs" else ".d.cts")
            if declaration.is_file():queue.append(declaration)
        if path.suffix not in (".ts", ".mts", ".cts", ".js", ".mjs", ".cjs", ".tsx"):
            continue
        for match in pattern.finditer(data.decode()):
            dependency = path.parent / match[1]
            if dependency.is_file():
                queue.append(dependency)
        if mode!="test":
            for match in module_pattern.finditer(data.decode()):
                selected=local_export(match[1])
                if selected is None:continue
                alias,package,entry=selected
                module=module_root/alias
                if not module.is_symlink():module.symlink_to(root/package.relative_to(checkout),target_is_directory=True)
                queue.append(package/"package.json")
                if entry is not None and entry.is_file():queue.append(entry)
    reference = os.environ.get("SEMIO_PROOF_FIXTURE_ROSTER")
    if reference and checkout != origin:
        selected = set(json.loads((checkout/".snapshot.json").read_bytes())["selection"]["entries"])
        reference_inputs = json.loads(Path(reference).read_bytes())
        supplements = {}
        for name, digest in reference_inputs.items():
            relative = Path(name)
            if relative.is_absolute() or ".." in relative.parts:
                raise ValueError("Relative fixture source required")
            if name in files or relative.parts[0] == ".🧬semio":
                continue
            if relative.parts[0] in selected:
                material = checkout/relative
                if not material.is_file():
                    continue
                data = material.read_bytes()
                digest = hashlib.sha256(data).hexdigest()
            else:
                data = (origin/relative).read_bytes()
                if hashlib.sha256(data).hexdigest() != digest:
                    raise ValueError("Supplemental fixture source changed: "+name)
            target = root/relative
            if len(str(target))>256: raise ValueError(target)
            target.parent.mkdir(parents=True,exist_ok=True)
            target.write_bytes(data)
            supplements[name]=digest
        files.update(supplements)
        print("Authenticated supplemental fixture inputs:",len(supplements),flush=True)
    focused=[str(root / logical(entry)) for entry in entries]
    if mode == "typecheck":
        config=json.loads((checkout/"tsconfig.json").read_bytes())
        config["include"]=[]
        config["exclude"]=[]
        config["files"]=focused
        config["compilerOptions"]["typeRoots"]=[str(root/"node_modules/@types"),str(root/"node_modules")]
        config["compilerOptions"]["types"]=["node","bun","bun-types"]
        project=root/"tsconfig.json"
        project.write_text(json.dumps(config))
        compiler=root/"node_modules/typescript/bin/tsc"
        command=[str(Path.home()/".local/share/semio/node/v24.15.0/bin/node"),compiler,"--noEmit","-p",project]
    else:
        command=[bun,"test",*focused]
        if mode == "affected-arguments":
            command.extend(["-t","owned native worker selects and plans against the original graph and phase|the documented flags are exactly the flags"])
    environment={**os.environ,"SEMIO_TOOL_PYTHON":sys.executable,"SEMIO_WORKSPACE_ROOT":str(root),"REPO_ROOT":str(root)}
    if mode == "fresh-owner":
        environment.setdefault("SEMIO_PROOF_AUTHORED_TOOL_CHECKOUT",str(origin))
    if public_mode:
        private=Path(cleanup.enter_context(tempfile.TemporaryDirectory(prefix="gp-",dir=volume/"n")))
        if captured_mode:
            shutil.copytree(root,private,dirs_exist_ok=True,symlinks=True)
            local_namespace=private/"node_modules/@semio-tech"
            for entry in local_namespace.iterdir():
                target=entry.readlink()
                try: local=target.relative_to(root)
                except ValueError: continue
                entry.unlink()
                entry.symlink_to(private/local,target_is_directory=True)
            manifest=private/"package.json"
            declared=json.loads(manifest.read_bytes())
            if mode!="fresh-owner":
                declared["workspaces"]=[workspace for workspace in declared["workspaces"]
                                        if (private/workspace/"package.json").is_file()]
            manifest.write_text(json.dumps(declared,ensure_ascii=False))
            if mode=="fresh-owner":
                staged_rules=private/precision_input.relative_to(checkout)
                precision_case=os.environ.get("SEMIO_PROOF_AUTHORED_PRECISION","authored")
                if precision_case=="absent":
                    staged_rules.unlink()
                elif precision_case=="invalid":
                    staged_rules.write_text('{"version":1}\n')
            if os.environ.get("SEMIO_PROOF_NATIVE_CAPTURE_TRACE")=="1":
                capture=private/graph.relative_to(checkout)/"📥️inference/♻️revision/📋️roster/📌️capture/🟦️.ts"
                data=capture.read_text()
                trace=data.replace(" }catch{\n  checkScriptInvocation(original);",
                    " }catch(error){\n  console.error('capture refused',error);checkScriptInvocation(original);")
                trace=trace.replace('Error("Conformance Source is outside the admitted selection")',
                    'Error("Conformance Source is outside the admitted selection: "+path)')
                trace=trace.replace('Error("Graph authority differs from held Source")',
                    'Error("Graph authority differs from held Source: "+row.path)')
                trace=trace.replace("if(effective===undefined)return undefined;",
                    "if(effective===undefined){console.error('capture unverified receipt');return undefined;}")
                assert data!=trace
                capture.write_text(trace)
            if os.environ.get("SEMIO_PROOF_NATIVE_CAPTURE_COMPARE")=="1":
                launch=private/library.relative_to(checkout)/"🏗️build/📥️source/🔏️closure/🚪️command/🟦️.ts"
                data=launch.read_text()
                selection='if(environment[policy.environment]===String(policy.version)){'
                assert data.count(selection)==1
                launch.write_text(data.replace(selection,selection.replace(")){",')&&environment.SEMIO_PROOF_CATALOGUE_BASELINE!=="1"){')))
            environment["SEMIO_PROOF_NATIVE_CAPTURE"]="1"
        environment.update(SEMIO_PRIVATE_REPOSITORY=str(private),SEMIO_TOOL_BUN=str(bun),SEMIO_PROOF_NATIVE_CURRENT_CATALOGUE="1",
            SEMIO_PROOF_NATIVE_OWNER_REGISTRY="1",SEMIO_PROOF_NATIVE_OWNER_REGISTRY_REAL="1",
            SEMIO_PROOF_COMMAND_CUSTODY="1",SEMIO_PROOF_TRACE_START="1",SEMIO_NATIVE_STORAGE_BACKEND="directory-partition",
            SEMIO_TEST_SANDBOX=str(volume),SEMIO_PRIVATE_REPOSITORY_PARENT=str(volume/"n"))
    label=os.environ.get("SEMIO_PROOF_GRAPH_REPORT_LABEL",mode)
    if not re.fullmatch(r"[a-z0-9-]+",label):
        raise ValueError("Bounded Graph proof report name required")
    report=generated/f"physical-graph-{label}.log"
    if mode=="fresh-owner":
        def retire_fixture_host():
            after=report.with_name(report.stem+"-retirement.log")
            script=root/logical(ticket/"retire-authored-fixture-hosts.mjs")
            with after.open("w") as notes:
                subprocess.run([bun,script,root,private],cwd=root,env=environment,stdout=notes,stderr=subprocess.STDOUT,timeout=20,check=True)
        cleanup.callback(retire_fixture_host)
    print(f"{mode}: staged {len(files)} authored files under {root}",flush=True)
    (generated / f"physical-graph-{label}-inputs.json").write_text(json.dumps(files, ensure_ascii=False))
    with report.open("wb") as output:
        result = subprocess.run(command,cwd=root,env=environment,stdout=output,stderr=subprocess.STDOUT,
                                timeout=515 if environment.get("SEMIO_PROOF_WARM_INPUTS")=="paired" else 365 if environment.get("SEMIO_PROOF_WARM_INPUTS")=="candidate" else 325 if environment.get("SEMIO_PROOF_WARM_INPUTS")=="baseline" else 260 if environment.get("SEMIO_PROOF_DASHBOARD_FLEET_REFUSAL")=="1" else 210 if environment.get("SEMIO_PROOF_NATIVE_EARLY_CATALOGUE")=="1" else 190 if mode=="fresh-owner" else 150 if public_mode else 60,check=False)
    print(len(files),result.returncode,report.read_text(errors="replace")[-1700:])
    sys.exit(result.returncode)
