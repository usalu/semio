import argparse
import json
import re
import sqlite3
from pathlib import Path

FILES = {
    "actor": "🧰️framework/🔨️modules/🎭️actor/🦀️.rs",
    "actor_receipt": "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🦀️.rs",
    "plugin": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs",
    "world": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs",
    "window": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs",
    "python": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🚪️entry/🟦️.ts",
    "driver": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",
    "artifact": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts",
    "compiler": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts",
}


def checks(files, compact=False, persistent=False, quota=False):
    plugin = files["plugin"]
    prelude = re.search(r"pub mod plugin_app_close_prelude\s*\{(.*?)\n\}", plugin, re.S)
    world = re.search(r"pub use world3d_host::\s*\{(.*?)\};", plugin, re.S)
    actor = re.search(r'#\[path\s*=\s*"🖼️wire-turn/📨️host-receipt/🦀️.rs"\]\s*pub mod host_receipt\s*;', files["actor"])
    python = re.search(r'function requireCapturedPlaygroundPythonV1\([^}]+\).*?\n\}', files["python"], re.S)
    scoped = python.group(0) if python else ""
    artifact = files["artifact"]
    compiler = files["compiler"]
    wait = next((line for line in artifact.splitlines() if "await awaitCompilerProductLaneV1(" in line), "")
    acquire = next((line for line in artifact.splitlines() if "withRepositoryCompilerStoreProductV1(store" in line), "")
    result = {
        "actor_receipt": bool(actor and files["actor_receipt"]),
        "world3d": bool(world and re.search(r"\bworld3d_grid_selection_json\b", world.group(1)) and "world3d_selection_json_with_hovered_ids" not in world.group(1) and re.search(r"pub\s+fn\s+world3d_grid_selection_json\b", files["world"])),
        "carrier": bool(prelude and "pub use semio_plugin_window_transient::PAGED_TEXT_CARRIER_LEAF_BYTES;" in prelude.group(1) and re.search(r"pub\s+const\s+PAGED_TEXT_CARRIER_LEAF_BYTES\b", files["window"])),
        "python": all(text in scoped for text in ['pythonEnvironmentOfProjectV1(root,"workspace"', 'repositoryCachePartitionRootV1(workspace,"dependencies")', 'repositoryCachePartitionRootV1(workspace,"tools")', "pythonEnvironmentInterpreterV1", "existsSync"]),
        "descriptor": "...heldLane" in wait and "...heldLane" in acquire and all(text in files["driver"] + "\n" + artifact + "\n" + compiler for text in ["withOrdinaryDescriptorLaneV1(repoRoot,sourceRoot,options.snapshotDigest,options.invocation,options.control,ensure)", "requireOrdinaryDescriptorLaneV1", "{ordinaryCut:options.descriptorLaneOrdinary}", "requireOrdinaryDescriptorLaneV1(invocation,ordinaryCut,control).sourceDigest", "compilerLaneSourceDigestV1(captured.sourceCut"]),
    }
    if compact:
        instance = files["instance"]
        policy = json.loads(files["instance_schema"])["definitions"]["Policy"]["const"]
        def part(name, following):
            start = instance.find("function " + name)
            end = instance.find(following, start) if start >= 0 else -1
            return instance[start:end] if start >= 0 and end > start else ""
        base = part("serveInstanceBaseV1", "export type ServeInstanceLayoutV1")
        layout = part("serveInstanceLayoutV1", "export function parseServeInstanceLeaseV1")
        listing = part("listServeInstancesV1", "export function allocateServeInstancePortV1")
        environment = part("serveInstanceEnvironmentV1", "export function serveInstanceRootsV1")
        roots = part("serveInstanceRootsV1", "function replaceDirectory")
        projected = part("requireServeInstanceProjectedPathsV1", "export async function seedServeInstanceV1")
        seed = instance[instance.find("function seedServeInstanceV1"):]
        seed = seed[:seed.find("swapIn(")] if "swapIn(" in seed else ""
        result["compact_instance"] = (
            [policy.get("directory"), policy.get("modules"), policy.get("extensions")] == ["i", "m", "e"]
            and all(s in base for s in ['repositoryCachePartitionRootDataV1(workspace,"products")', "sourceCutProductsRootV1(products,sourceCut)", "SERVE_INSTANCE_POLICY_V1.directory,profile"])
            and all("serveInstanceBaseV1(workspace, profile, sourceCut)" in section for section in [layout, listing, roots])
            and "SERVE_INSTANCE_POLICY_V1.modules" in layout and "SERVE_INSTANCE_POLICY_V1.extensions" in layout
            and "[SERVE_INSTANCE_POLICY_V1.environment]: layout.root" in environment
            and "SERVE_INSTANCE_POLICY_V1.environment" in roots
            and "path.length>maximum" in projected and "Buffer.byteLength(path)>maximum" in projected
            and all(s in seed for s in ["requireServeInstanceProjectedPathsV1([layout.extensions,join(dirname(layout.extensions),temporary)]", "requireServeInstanceProjectedPathsV1([join(layout.modules,shared),join(layout.modules,temporary)]", "requireServeInstanceProjectedPathsV1([join(layout.modules,name),join(layout.modules,temporary)]"])
        )
    if persistent:
        reset, opening = files["reset"], files["opening"]
        schema = json.loads(files["reset_schema"])["$defs"]
        start = reset.find("function openRepositoryCachePartitionV1")
        opener = reset[start:] if start >= 0 else ""
        direct = opener.find('if(process.platform!=="darwin"||id==="state")return attempt();')
        recovery = opener.find("withInactivePublicationRecoveryV1(")
        attempt = opening[opening.find("function openRepositoryCachePartitionAttemptV1"):]
        reset_guard = reset[reset.find("function resetInactiveCachePartitionControlV1"):]
        result["persistent_state"] = (
            "state" not in schema["Partition"]["enum"] and "state" not in schema["Profile"]["enum"]
            and 0 <= direct < recovery
            and all(text in opener[:direct] for text in ["checkResourceLeaseControl(control)", "requireRepositoryPartitionFitsHostV1(workspace,id)", "openRepositoryCachePartitionAttemptV1(workspace,id,control"])
            and all(text in attempt[:2000] for text in ["checkResourceLeaseControl(control)", "requireRepositoryWorkspaceRootV1(workspace)", "declaration=budget.partitions[id]", "if(!declaration"])
            and 'open(workspace,"state",control)' in opening
            and 'validateJsonSchemaSubset({$defs:schema.$defs,$ref:"#/$defs/Partition"},partition)' in reset_guard[:2000]
        )
    if quota:
        policy = json.loads(files["storage_schema"])["definitions"]["Policy"]
        fields = policy["properties"]
        state, storage, journal, producer = (files[name] for name in ["state_owner", "storage", "journal", "state_producer"])
        result["persistent_quota"] = (
            policy.get("additionalProperties") is False
            and fields["maximumArtifactBytes"].get("minimum") == 0
            and fields.get("maximumPersistentBytes", {}).get("type") == "integer"
            and fields["maximumPersistentBytes"].get("minimum") == 1
            and "maximumPersistentBytes" not in policy["required"]
            and "maximumPersistentBytes?:number" in journal
            and all(s in state for s in ["(parentPolicy.maximumPersistentBytes??0)<policy.chargeBytes", "maximumArtifactBytes:0,maximumPersistentBytes:policy.filesystemBytes"])
            and "maximumPersistentBytes:persistentStatePolicyV1().chargeBytes" in producer
            and all(s in journal for s in ["function requireNativeStorageDisjointQuotaV1", "artifact>workspace-persistent", 'row.kind==="persistent-state"', "stateBytes>persistent", "otherBytes>artifact"])
            and all(s in storage for s in ['allocation.kind==="persistent-state"?(policy.maximumPersistentBytes??0)', 'request.kind==="persistent-state"?(policy.maximumPersistentBytes??0)', "state.allocations,allocation", "state.allocations,selected?undefined:request", "maximumPersistentBytes:options.policy.maximumPersistentBytes},state.allocations)"])
        )
    return result


def main():
    parser = argparse.ArgumentParser(description="Check source seams in a caller-authenticated source root; this does not establish custody or compile it.")
    parser.add_argument("root", type=Path)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--require-compact-instance", action="store_true")
    parser.add_argument("--require-persistent-state", action="store_true")
    parser.add_argument("--require-persistent-quota", action="store_true")
    args = parser.parse_args()
    if not args.root.is_absolute() or not args.root.is_dir():
        parser.error("an existing absolute authenticated-source root is required")
    files = {name: (args.root / path).read_text() for name, path in FILES.items()}
    if args.require_compact_instance:
        instance = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/"
        files.update(instance=(args.root / instance / "🟦️.ts").read_text(), instance_schema=(args.root / instance / "🧬️schema/🔣️.json").read_text())
    if args.require_persistent_state:
        opening = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/"
        files.update(opening=(args.root / opening / "🟦️.ts").read_text(), reset=(args.root / opening / "♻️reset/🟦️.ts").read_text(), reset_schema=(args.root / opening / "♻️reset/🧬️schema/🔣️.json").read_text())
    if args.require_persistent_quota:
        native = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/"
        opening = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/"
        files.update(storage=(args.root / native / "🟦️.ts").read_text(), storage_schema=(args.root / native / "🧬️schema/🔣️.json").read_text(), journal=(args.root / native / "📜️journal/🟦️.ts").read_text(), state_owner=(args.root / "🧰️framework/🔨️modules/🏃️process/💾️state/🟦️.ts").read_text(), state_producer=(args.root / opening / "📐️layout/🟦️.ts").read_text())
    result = checks(files, args.require_compact_instance, args.require_persistent_state, args.require_persistent_quota)
    print(json.dumps({"source_root": str(args.root), "checks": result, "custody_verified": False}, ensure_ascii=False))
    if not all(result.values()):
        raise SystemExit(1)
    if args.self_test:
        cases = json.loads(Path(__file__).with_name("frozen-source-preflight-cases.json").read_text())
        database = sqlite3.connect(":memory:")
        database.execute("create table cases (name text, expected integer, observed integer)")
        for case in cases:
            if case.get("optional") == "compact" and not args.require_compact_instance or case.get("optional") == "persistent" and not args.require_persistent_state or case.get("optional") == "quota" and not args.require_persistent_quota:
                continue
            source = files[case["file"]]
            assert source.count(case["old"]) == 1, case
            altered = dict(files, **{case["file"]: source.replace(case["old"], case["new"], 1)})
            database.execute("insert into cases values (?, 0, ?)", (case["check"], int(checks(altered, args.require_compact_instance, args.require_persistent_state, args.require_persistent_quota)[case["check"]])))
        assert database.execute("select count(*) from cases where expected != observed").fetchone()[0] == 0
        print(f"independent SQLite replay: {database.execute('select count(*) from cases').fetchone()[0]} negative cases passed")


if __name__ == "__main__":
    main()
