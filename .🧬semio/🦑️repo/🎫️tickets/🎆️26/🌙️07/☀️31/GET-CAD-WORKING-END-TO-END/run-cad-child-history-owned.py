"""⏳️ Run a declared CAD acceptance scope on one witnessed Repo Cargo snapshot."""
import argparse,hashlib,importlib.util,json,os,re,signal,subprocess,sys,time
from pathlib import Path
from shutil import disk_usage
from watch_priority_owners import alive,confirmed_alive,parse_watch_args
sys.dont_write_bytecode=True
TICKET=Path(__file__).resolve().parent;ROOT=TICKET.parents[6];OUT=TICKET/"🗑️generated"
CAD=Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
MANIFEST=CAD/"📦️packages/🦀️rust/Cargo.toml"
TRACKED=(MANIFEST,CAD/"🧪️tests/🧩️suites/⏪️history-convergence/🦀️.rs",CAD/"🧪️tests/🧰️fixture/⏪️history/🦀️.rs",Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs"),Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs"))
LAW="context::child_history_edits_end_to_end"
PANE_LAWS=("view_model::pane_addressed_by_open_window_instance_id_resolves","view_model::pane_addressed_window_commands_reject_a_foreign_or_unknown_pane")
PANE_TRACKED=(
    MANIFEST, CAD/"🧪️tests/🧩️suites/👁️view-model/🦀️.rs", CAD/"🧪️tests/🔬️unit/👁️view-model/🦀️.rs",
    CAD/"🧪️tests/🔬️unit/👁️view-model/🔣️pane-address.json", CAD/"🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs",
    CAD/"🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs",
    CAD/"🎮️commands/🤝️engagement/🦀️.rs",
    CAD/"🎮️commands/🖼️reference/🦀️.rs", CAD/"🎮️commands/🧰️utility/🦀️.rs", CAD/"🧰️kit/🦀️.rs",
    CAD.parent/"📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🛡️placeWall.json",
)
STORE=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store")
STORE_MANIFEST=STORE/"📬️one-item-owners/📦️packages/🦀️rust/Cargo.toml"
STORE_LAWS=("quick::mutation_apply_recovers_pending_original_replies_exactly_once","post_handback_authenticates_the_moved_original_and_rejects_foreign_post")
STORE_TRACKED=(STORE_MANIFEST,STORE/"📬️paged-one-item/🧬️mutation-apply/🦀️.rs",STORE/"📬️paged-one-item/🧬️mutation-apply/commit-post.rs",STORE/"📬️paged-one-item/🧬️mutation-apply/🧪️tests/🦀️.rs",Path("🧰️framework/🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"),Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs"))

CATALOG = Path("🌎️hub/🗿️artifact-authority/🔏️trusted-catalog")
CATALOG_TESTS = CATALOG / "🧪️tests/🔬️unit/🧪️owned-guest-laws/🦀️.rs"
CATALOG_MANIFEST = CATALOG / "🧪️tests/🏛️laws/📦️packages/🦀️rust/Cargo.toml"
CATALOG_HOST = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🎭️guest-runtime/🗂️wasmtime-guest-runtime-and-codec-dispatch/🦀️.rs")
CATALOG_LAWS = (
    "unit::no_codec_call_is_served_from_a_row_its_component_has_not_answered",
    "unit::verified_guest_codec_calls_reuse_the_resident_compiled_parent",
    "unit::guest_codec_tables_answer_like_the_linked_native_codecs",
)
CATALOG_TRACKED = (CATALOG_MANIFEST, CATALOG_TESTS, CATALOG_HOST) + tuple(
    CATALOG / path for path in (
        "🏗️loader/🦀️.rs", "📚️verified-catalog/🦀️.rs", "🗜️guest-codec/🦀️.rs",
        "🧊️guest-residency/🦀️.rs", "🧪️tests/🏛️laws/🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs",
    )
)


MESH = Path("🧰️framework/🔨️modules/🏗️mesh-engine")
MESH_MANIFEST = MESH / "📦️packages/🦀️rust/Cargo.toml"
MESH_TESTS = MESH / "🚪️io/📝️text/🧪️tests/🧬️ownership"
MESH_OBJ = MESH / "🚪️io/📝️text/🦀️.rs"
MESH_OBJ_FIXTURE = MESH_TESTS / "🔣️obj-normals.json"
OBJ_LAWS = (
    "obj_face_normals_follow_each_corner_independently_of_position",
    "obj_without_normals_keeps_faces_and_invalid_references_are_refused",
    "obj_round_trip_preserves_positions_and_indices",
)
MESH_TRACKED = (MESH_MANIFEST, MESH_OBJ, MESH_OBJ_FIXTURE) + tuple(
    MESH / path for path in (
        "🦀️.rs", "📋️model/📦️packages/🦀️rust/Cargo.toml", "📋️model/🦀️.rs",
        "📋️model/🧬️fields/🦀️.rs",
    )
)
OBJ_TRACKED = MESH_TRACKED + (MESH / "🧪️tests/🔬️obj/🦀️.rs", MESH / "🧪️tests/🧰️support/🦀️.rs")
BREP = Path("🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io")
BREP_MANIFEST = BREP / "📦️packages/🦀️rust/Cargo.toml"
BREP_LAWS = (
    "tests::indexed_obj_normals_preserve_imported_face_orientation",
    "tests::import_stl_produces_faces",
    "tests::stl_admission_preserves_geometry_for_prefixed_ascii_and_exact_binary",
    "original_stl::tests::retained_stl_preserves_prefixed_ascii_and_binary_geometry",
)
BREP_TRACKED = (BREP_MANIFEST,) + MESH_TRACKED + tuple(
    BREP / path for path in (
        "🦀️.rs", "🏗️original-import/🦀️.rs", "📥️original-stl/🦀️.rs",
        "📥️original-stl/🧪️tests/🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs",
        "🧪️tests/🔬️unit/🔣️stl-prefix.json",
    )
)


SEW = BREP.parents[1] / "🛠️operations"
SEW_MANIFEST = SEW / "📦️packages/🦀️rust/Cargo.toml"
SEW_LAWS = (
    "sew::tests::sew_vertex_tolerance_vectors",
    "sew::tests::sew_faces_joins_nearby_vertices_across_cells",
    "sew::tests::sew_vertex_cell_preserves_multiple_representatives",
)
SEW_TRACKED = (SEW_MANIFEST, SEW / "🦀️.rs") + tuple(SEW / "🧵️sew" / path for path in (
    "🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs", "🧪️tests/🔣️vertex-tolerance.json",
))


ACTOR = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
COMPOSITION_ADMISSION = Path("🧰️framework/🔨️modules/🧬️schema/🧩️composition/📥️admission")
PAID_CAD_TEST = CAD / "🧪️tests/🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs"
PAID_CAD_LAW = "command_fixtures_and_retained_lanes::every_example_load_is_admitted_and_settles_through_the_host_document_archive_door"
PAID_CAD_TRACKED = (
    MANIFEST, PAID_CAD_TEST, CAD / "🧪️tests/🧩️suites/🪢️commands-lanes/🦀️.rs",
    CAD / "🪟️editor-and-interaction-scope/🦀️.rs",
) + tuple(COMPOSITION_ADMISSION / path for path in (
    "🦀️.rs", "🧺️owned-pages.rs", "🧪️tests/🦀️.rs",
    "🧪️tests/🧺️owned-pages.json", "🧪️tests/🧺️owned-pages.schema.json", "🧪️tests/🧺️pages-law.json",
)) + tuple(ACTOR / path for path in (
    "🦀️.rs", "📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/📋️child-row.rs",
    "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs",
    "📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs",
    "📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs",
    "🧵️instance/🪆️children/📍️query-frame/📄️paged-query.rs",
    "🧵️instance/📥️staging/🧬️composer-api/🦀️.rs",
    "🧵️instance/📥️staging/🧬️composer-api/📖️root-read.rs",
))


STDIO = Path("🌎️hub/🧩️compositions/🗄️stdio")
STDIO_CAD = STDIO / "🧩️extensions/🛠️cad"
STDIO_REGISTRATION = STDIO_CAD / "🧪️tests/🗂️registered-surfaces/🦀️.rs"
STDIO_LAWS = (
    "the_assembly_registers_the_apps_of_the_committed_descriptor",
    "every_registered_dialect_has_exactly_one_editor_and_one_viewer",
    "the_hosted_kinds_and_activations_match_the_committed_descriptor",
)
STDIO_TRACKED = (Path("🌎️hub/Cargo.toml"), Path("🌎️hub/Cargo.lock"), STDIO_REGISTRATION) + tuple(
    STDIO_CAD / path for path in (
        "🦀️.rs", "📦️packages/🦀️rust/Cargo.toml", "🧩️component/🔣️.json",
        "🧩️component/🛂️.descriptor.semio",
        "🧩️apps/✏️editors/🦀️.rs", "🧩️apps/✏️editors/📦️packages/🦀️rust/Cargo.toml",
        "🧩️apps/👁️viewers/🦀️.rs", "🧩️apps/👁️viewers/📦️packages/🦀️rust/Cargo.toml",
        "🧩️apps/✏️editors/🪪️registration/🦀️.rs", "🧩️apps/✏️editors/🪪️registration/📦️packages/🦀️rust/Cargo.toml",
        "🧩️apps/👁️viewers/🪪️registration/🦀️.rs", "🧩️apps/👁️viewers/🪪️registration/📦️packages/🦀️rust/Cargo.toml",
        "🧩️component/🦀️.rs", "🧩️component/📦️packages/🦀️rust/Cargo.toml",
    )
) + tuple(
    STDIO / path for path in (
        "🧩️composition/🔣️.json", "🧩️composition/🟦️.ts", "🧩️composition/📋️contract/🟦️.ts",
        "🧩️composition/🛠️prepare/🟦️.ts", "📦️packages/🦀️rust/🛠️prepare/📜️script.ts",
        "📦️packages/🦀️rust/🛠️prepare/📋️project.json",
    )
)
STDIO_ORIGINAL_JOB = "4d0ec22b-bc15-4ea0-aebe-a9902a8fc4c1"
STDIO_ORIGINAL_KEY = "cargo --store=shared#8e200cce279e@7b41287312f95d08"
NATIVE_STORAGE_RELIEF=Path("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🧬️schema/🔣️.json")


def parse_arguments(argv=None):
 parser=argparse.ArgumentParser(add_help=False);parser.add_argument("--scope",choices=("cad","cad-pane-address","retained-store","trusted-catalog","mesh-obj","mesh-brep","mesh-sew","paid-cad-read","stdio-registration"),default="cad")
 parser.add_argument("--wait-native-storage",action="store_true")
 parser.add_argument("--wait-grant",action="append",default=[])
 parser.add_argument("--wait-graph-owner",type=int)
 parser.add_argument("--retry-stdio-from")
 scope,remaining=parser.parse_known_args(argv)
 if scope.retry_stdio_from and (scope.scope!="stdio-registration" or not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",scope.retry_stdio_from)):
  parser.error("--retry-stdio-from requires a Stdio registration attempt label")
 args=parse_watch_args(remaining);args.scope=scope.scope;args.wait_native_storage=scope.wait_native_storage
 if any(not re.fullmatch(r"[A-Za-z0-9_-]{22}",grant) for grant in scope.wait_grant):
  parser.error("--wait-grant needs an exact Repo capacity grant ID")
 if scope.wait_graph_owner is not None and not 1<=scope.wait_graph_owner<=2147483647:
  parser.error("--wait-graph-owner needs a positive process ID")
 args.wait_grant=scope.wait_grant
 args.wait_graph_owner=scope.wait_graph_owner
 args.retry_stdio_from=scope.retry_stdio_from;return args

def active_capacity_grants(sample, identities, now, graph_owner=None):
 """📊️ Find exact grants in a fresh Repo capacity report, or return unknown."""
 if not isinstance(sample,dict) or not isinstance(sample.get("host"),dict):return None
 at=sample["host"].get("atMs");grants=sample.get("grants")
 if type(at) is not int or not 0<=now-at<30000 or not isinstance(grants,list):return None
 if any(not isinstance(grant,dict) or not isinstance(grant.get("id"),str) for grant in grants):return None
 if graph_owner is not None and any(type(grant.get("pid")) is not int or not isinstance(grant.get("operation"),str) for grant in grants):return None
 return {grant["id"] for grant in grants if grant["id"] in identities or
         graph_owner is not None and grant["pid"]==graph_owner and grant["operation"]=="graph-plan"}

def read_capacity_grants(identities, graph_owner=None):
 """🪪️ Observe named Repo grants without reserving or releasing any capacity."""
 try:
  result=subprocess.run(["repo","capacity","status","--json","--lang=en"],cwd=ROOT,check=True,capture_output=True,text=True,timeout=15)
  return active_capacity_grants(json.loads(result.stdout),identities,time.time_ns()//1000000,graph_owner)
 except (OSError,ValueError,subprocess.SubprocessError):return None

def native_storage_backing():
 """🧩️ Resolves the compiler image to the host backing path using the Repo storage contract."""
 program=(
  'const {machinePathV1}=await import("./🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");'
  'const {nativeImageShardPartitionOfV1}=await import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");'
  'const store=machinePathV1(process.cwd(),".cache/b/r/m");'
  'process.stdout.write(JSON.stringify(nativeImageShardPartitionOfV1(store)??store));'
 )
 query=["repo","tools","exec","--light","bun","--","-e",program]
 result=subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30)
 backing=Path(json.loads(result.stdout))
 if not backing.is_absolute():raise ValueError("Native compiler backing path is not absolute")
 return backing

def native_storage_deficit(backing):
 """💽️ Measures the physical host shortfall against the native compiler's declared critical watermark."""
 policy=json.loads((ROOT/NATIVE_STORAGE_RELIEF).read_text())["definitions"]["Protocol"]["const"]
 return max(0,policy["criticalHostFreeBytes"]-disk_usage(backing).free)

def scope_config(scope):
 if scope=="cad":return {"name":"cad-child-history","manifest":MANIFEST,"package":"semio-s-artifact-cad-cad-editor","test":"cad_editor_history_convergence","laws":(LAW,),"tracked":TRACKED}
 if scope=="cad-pane-address":return {"name":"cad-pane-address","manifest":MANIFEST,"package":"semio-s-artifact-cad-cad-editor","test":"cad_editor_view_model","laws":PANE_LAWS,"tracked":PANE_TRACKED}
 if scope=="retained-store":return {"name":"retained-store-history","manifest":STORE_MANIFEST,"package":"semio-os-store-one-item-batch","test":"mutation_apply","laws":STORE_LAWS,"tracked":STORE_TRACKED}
 if scope=="trusted-catalog":return {"name":"trusted-catalog-guest","manifest":CATALOG_MANIFEST,"package":"semio-hub-trusted-catalog-laws","test":None,"laws":CATALOG_LAWS,"tracked":CATALOG_TRACKED}
 if scope=="mesh-obj":return {"name":"cad-mesh-obj","manifest":MESH_MANIFEST,"package":"semio-framework-mesh-engine","test":"obj_codec","laws":OBJ_LAWS,"tracked":OBJ_TRACKED}
 if scope=="mesh-brep":return {"name":"cad-mesh-brep","manifest":BREP_MANIFEST,"package":"semio-framework-3d-brep-mesh-io","test":None,"laws":BREP_LAWS,"tracked":BREP_TRACKED}
 if scope=="mesh-sew":return {"name":"cad-mesh-sew","manifest":SEW_MANIFEST,"package":"semio-framework-3d-brep-construction","test":None,"laws":SEW_LAWS,"tracked":SEW_TRACKED}
 if scope=="paid-cad-read":return {"name":"cad-paid-root-read","manifest":MANIFEST,"package":"semio-s-artifact-cad-cad-editor","test":"cad_editor_commands_lanes","laws":(PAID_CAD_LAW,),"tracked":PAID_CAD_TRACKED}
 if scope=="stdio-registration":return {"name":"stdio-registration-source-bound","manifest":STDIO_TRACKED[0],"package":"semio-hub-stdio-cad","test":"registered_surfaces","laws":STDIO_LAWS,"tracked":STDIO_TRACKED}
 raise ValueError("unknown scope")

def cargo_command(config):
 target = ["--lib"] if config["test"] is None else ["--test", config["test"]]
 return ["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","--manifest-path",str(ROOT/config["manifest"]),"-p",config["package"],*target,"--message-format=json","--",*config["laws"],"--exact","--test-threads=1","--nocapture"]
WAIT_SECONDS=28800;RUN_SECONDS=21600
spec=importlib.util.spec_from_file_location("fresh_component",TICKET/"run-cad-fresh-component.py");fresh=importlib.util.module_from_spec(spec);spec.loader.exec_module(fresh)

def named_verdict(text,code,laws=(LAW,)):
 rows=[];summaries=[];pending=None
 for line in text.splitlines() if isinstance(text,str) else text:
  line=line.rstrip("\n")
  if pending is not None:
   if line=="ok":rows.append((pending,"ok"))
   pending=None
  if hit:=re.fullmatch(r"test (\S+) \.\.\. (ok|FAILED|ignored)",line):rows.append((hit[1],hit[2]))
  elif hit:=re.fullmatch(r"test (\S+) \.\.\. \[repo\] still working after \d+ s; last phase started: source\.inventory\.imports",line):pending=hit[1]
  if line.startswith("test result:"):summaries.append(line)
 return code==0 and len(rows)==len(laws) and sorted(rows)==sorted((law,"ok") for law in laws) and len(summaries)==1 and re.match(rf"^test result: ok\. {len(laws)} passed; 0 failed; 0 ignored(?:;|$)",summaries[0]) is not None

def source_binding(text,snapshot):
 lines=text.splitlines() if isinstance(text,str) else text
 rows=[match[1] for line in lines if (match:=re.fullmatch(r"Result is bound to source snapshot (sha256:[a-f0-9]{12,64}) \(root\)\.\s*",line))]
 return snapshot is not None and rows==[snapshot]

def held_sources_unchanged(witness):
 """🔏 Require the retained lane and receipt to match the first compiler input witness."""
 if witness is None:return False
 root=Path(witness["sourceRoot"])
 receipt=root.with_name(root.name+".receipt.json")
 expected=witness["snapshotReceiptSha256"]
 try:
  return (fresh.owner.digest(receipt)==expected
          and all(fresh.owner.digest(root/path)==sha for path,sha in witness["trackedSources"].items())
          and fresh.owner.digest(receipt)==expected)
 except OSError:return False

def cleanup_child(child,platform=os.name,send_group=None):
 if child.poll() is not None:return
 if platform!="nt" and send_group is None:send_group=os.killpg
 try:
  if platform=="nt":child.send_signal(signal.CTRL_BREAK_EVENT)
  else:send_group(child.pid,signal.SIGTERM)
 except ProcessLookupError:
  child.wait();return
 try:child.wait(timeout=30)
 except subprocess.TimeoutExpired:
  try:
   if platform=="nt":child.kill()
   else:send_group(child.pid,signal.SIGKILL)
  except ProcessLookupError:pass
  child.wait()

def stdio_scheduler_active(status):
    key_prefix = STDIO_ORIGINAL_KEY.split("@", 1)[0] + "@"
    active = status.get("running", []) + status.get("queued", [])
    return any(row.get("jobId") == STDIO_ORIGINAL_JOB or str(row.get("key", "")).startswith(key_prefix) for row in active)


def exact_stdio_retirement(status):
    """🧾 Require a terminal of the original scheduler job and no active duplicate."""
    if stdio_scheduler_active(status):
        return False
    matches = [
        row for row in status.get("finished", [])
        if row.get("jobId") == STDIO_ORIGINAL_JOB and row.get("key") == STDIO_ORIGINAL_KEY
        and row.get("exit") in ("ok", "failed", "cancelled", "expired")
    ]
    return len(matches) == 1


def captured_snapshots(cargo):
    return [match[1] for line in cargo if (match := re.fullmatch(
        r"Source snapshot (sha256:[a-f0-9]{12,64}): .*This run reads only the snapshot; .*", line))]


def stdio_storage_refusal(cargo):
    """💽️ Bind a precompile disk refusal to the one source snapshot the command used."""
    prefix = f"The host volume {ROOT / '.cache/b/r/m'} has only "
    refusals = [line for line in cargo if line.startswith(prefix)
                and "): no new lane or image growth is started until space is freed." in line]
    snapshots = captured_snapshots(cargo)
    compiled = any(re.search(r'^\s*(?:Compiling|Checking|Finished|Running|test result:)\b|"reason"\s*:\s*"compiler-', line)
                   for line in cargo)
    return (len(refusals) == len(snapshots) == 1 and not compiled
            and cargo.count("repository:command failed with exit code 1") == 1
            and source_binding(cargo, snapshots[0]))


def stdio_warden_exhausted(cargo, witness):
    """🛡️ Authenticate an exhausted Repo-managed memory retry before any registration verdict."""
    failed = "Internal error: [warden] the build cannot finish: the host warden cancelled 1 of its processes to keep this machine from running out of memory"
    exhausted = "It was queued again 2 time(s) and the host memory did not stay calm. Wait until the host memory is calm, then run the command again."
    terminal = "repository:command failed with exit code 1"
    if any(cargo.count(line) != 1 for line in (failed, exhausted, terminal)):
        return False
    failure, last_retry, exit_at = (cargo.index(line) for line in (failed, exhausted, terminal))
    if not failure < last_retry < exit_at or any(re.match(r"^(?:test \S+ \.\.\.|test result:)", line) for line in cargo):
        return False
    summary = [match[1] for line in cargo[failure + 1:last_retry] if (match := re.fullmatch(
        r"  - cargo pid ([1-9][0-9]*) \(.*\): .*within its grant of [0-9]+ MB, and was taken only because the host was in danger", line))]
    alarms = [match[1] for line in cargo[:failure] if (match := re.match(
        r"^cargo:test: process (?P<pid>[1-9][0-9]*) was ended with SIG(?:TERM|KILL) \(status none\) by the host memory warden "
        r"\(cancel, alarm (?P=pid)\.[a-f0-9]+@[0-9]+, reason danger, trigger compressed\): \[warden\] cancelled cargo pid (?P=pid) \(", line))]
    captured = captured_snapshots(cargo)
    return (len(summary) == len(captured) == 1 and alarms.count(summary[0]) == 1
            and (witness is None or isinstance(witness, dict) and witness.get("snapshot") == captured[0])
            and source_binding(cargo, captured[0]))


def stdio_retry_owner(receipt, log, cargo):
    """🧷 Authenticate a more recent retired Stdio attempt from its exact failure receipt."""
    config = scope_config("stdio-registration")
    if (receipt.get("version") != 1 or receipt.get("scope") != "stdio-registration"
            or receipt.get("passed") is not False
            or receipt.get("laws") != list(config["laws"]) or receipt.get("command") != cargo_command(config)):
        return None
    owner = re.fullmatch(r"Owner PID ([1-9][0-9]*); awaiting \[.*\]", log[0]) if log else None
    if owner is None or log[-1] != "Exact stdio-registration-source-bound UNVERIFIED OR FAILED":
        return None
    exit_code, witness = receipt.get("exitCode"), receipt.get("sourceWitness")
    if exit_code == 1 and witness is None and stdio_storage_refusal(cargo):
        return int(owner[1])
    if type(exit_code) is int and exit_code == 1 and stdio_warden_exhausted(cargo, witness):
        return int(owner[1])
    snapshot = witness.get("snapshot") if isinstance(witness, dict) else None
    if type(exit_code) is int and exit_code == 0 and receipt.get("scopedLiveSourcesUnchanged") is False:
        captured = captured_snapshots(cargo)
        if (len(captured) == 1 and (witness is None or snapshot == captured[0])
                and source_binding(cargo, captured[0]) and named_verdict(cargo, exit_code, config["laws"])):
            return int(owner[1])
    if exit_code == 137 and witness is None:
        captured = captured_snapshots(cargo)
        snapshot = captured[0] if len(captured) == 1 else None
    if (exit_code == 137 and isinstance(snapshot, str)
            and cargo.count("repository:command was killed by SIGKILL") == 1 and source_binding(cargo, snapshot)):
        return int(owner[1])
    return None

def stdio_fallback_allowed(predecessor=None):
    """🔐 Start a replacement only after lost proof and exact predecessor retirement."""
    if (OUT / "stdio-registration-linked-artifact.json").exists():
        return False
    if (OUT / "stdio-cad-current-native-proof-decode-fix-1" / "registration.log").is_file():
        return False
    if not (OUT / "stdio-registration-unlinked-held-source-1941.json").is_file():
        return False
    result = subprocess.run(
        ["repo", "scheduler", "status", "--json", "--lang=en"], cwd=ROOT, check=True,
        text=True, capture_output=True, timeout=30,
    )
    status = json.loads(result.stdout)
    if predecessor is None:
        return exact_stdio_retirement(status)
    if stdio_scheduler_active(status):
        return False
    prefix = f"stdio-registration-source-bound-{predecessor}"
    receipt = json.loads((OUT / f"{prefix}-receipt.json").read_text())
    log = (OUT / f"{prefix}.log").read_text().splitlines()
    cargo = (OUT / f"{prefix}-cargo.log").read_text(errors="replace").splitlines()
    owner = stdio_retry_owner(receipt, log, cargo)
    return owner is not None and not alive(owner)


def cargo_environment(environment):
 """🧊 Require the top-level Repo door to issue an immutable source snapshot."""
 inherited=("SEMIO_SOURCE_SNAPSHOT","SEMIO_SCRIPT_PROCESS_INVOCATION")
 if any(environment.get(name) for name in inherited):raise ValueError("A native proof requires its own top-level source snapshot")
 return {**environment,"SEMIO_LANGUAGE":"en","SEMIO_TICKET_DIR":str(TICKET),"RUST_MIN_STACK":"67108864",
         "SEMIO_SOURCE_SNAPSHOT_MODE":"on","SEMIO_SOURCE_SNAPSHOT_FRESH":"1"}


def terminate(_signum,_frame):raise KeyboardInterrupt

def main():
 args=parse_arguments();config=scope_config(args.scope);name=config["name"];logfile=OUT/f"{name}-{args.label}.log";detail=OUT/f"{name}-{args.label}-cargo.log";result=OUT/f"{name}-{args.label}-receipt.json"
 with logfile.open("x",encoding="utf-8",buffering=1) as log:
  def say(line):print(line,file=log,flush=True)
  if detail.exists() or result.exists():raise RuntimeError("unique output label required")
  say(f"Owner PID {os.getpid()}; awaiting {args.wait_pid}")
  if args.wait_grant:say(f"Awaiting Repo capacity grants {args.wait_grant}")
  if args.wait_graph_owner:say(f"Awaiting the graph-plan grants of resident PID {args.wait_graph_owner}")
  query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
  try:directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
  except (OSError,subprocess.SubprocessError) as error:say("SKIPPED: warden unavailable: "+str(error));return 2
  pending=set(args.wait_pid);deadline=time.monotonic()+WAIT_SECONDS
  backing=None;waiting_storage=False;waiting_memory=False;capacity_wait=None;graph_idle_since=None
  while time.monotonic()<deadline:
   pending={pid for pid in pending if alive(pid)}
   if not pending:
    if args.wait_grant or args.wait_graph_owner:
     active=read_capacity_grants(args.wait_grant,args.wait_graph_owner)
     message="Repo capacity census unavailable" if active is None else f"Repo capacity grants still active {sorted(active)}" if active else "No matching Repo grants in this capacity census"
     if message!=capacity_wait:say(message);capacity_wait=message
     if active is None or active:
      graph_idle_since=None
      time.sleep(10)
      continue
     if args.wait_graph_owner:
      now=time.monotonic()
      if graph_idle_since is None:graph_idle_since=now
      if now-graph_idle_since<10:
       time.sleep(10)
       continue
    try:
     state=json.loads((directory/"state.json").read_text());age=time.time()*1000-state["atMs"]
     if state.get("mode")=="enforce" and 0<=age<15000 and confirmed_alive(state["pid"]):
      if state.get("hold") is False:
       waiting_memory=False
       if args.wait_native_storage and backing is None:backing=native_storage_backing()
       deficit=native_storage_deficit(backing) if backing is not None else 0
       if not deficit:
        if waiting_storage:say("Native compiler backing volume satisfies its critical watermark")
        break
       if not waiting_storage:
        say(f"Waiting for native compiler storage at {backing}: {deficit} bytes below its declared critical watermark")
        waiting_storage=True
      elif state.get("hold") is True and not waiting_memory:
       say("Waiting for the enforcing memory guard to resume admissions")
       waiting_memory=True
    except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError):pass
   time.sleep(10)
  else:say("SKIPPED: priority owners, capacity grants, enforcing warden, or requested native storage unavailable");return 124
  if args.scope=="stdio-registration":
   try:allowed=stdio_fallback_allowed(args.retry_stdio_from)
   except (OSError,ValueError,TypeError,subprocess.SubprocessError) as error:
    say("SKIPPED: original Stdio terminal cannot be verified: "+str(error));return 2
   if not allowed:
    say("SKIPPED: exact Stdio retirement or lost-evidence condition not established");return 2
  tracked={path:hashlib.sha256((ROOT/path).read_bytes()).hexdigest() for path in config["tracked"]}
  cmd=cargo_command(config)
  try:environment=cargo_environment(os.environ)
  except ValueError as error:say("SKIPPED: "+str(error));return 2
  say("Command "+json.dumps(cmd,ensure_ascii=False));say("Scoped source hashes "+json.dumps({str(k):v for k,v in tracked.items()},ensure_ascii=False))
  group={"creationflags":subprocess.CREATE_NEW_PROCESS_GROUP} if os.name=="nt" else {"start_new_session":True}
  witness=None;snapshot=None;ambiguous=False;deadline=time.monotonic()+RUN_SECONDS
  with detail.open("x",encoding="utf-8") as output:
   child=subprocess.Popen(cmd,cwd=ROOT,env=environment,stdout=output,stderr=subprocess.STDOUT,**group)
   try:
    with detail.open(encoding="utf-8",errors="replace") as stream:
     while True:
      for line in stream:
       if match:=re.match(r"^Source snapshot (sha256:[a-f0-9]{12,64}): .*This run reads only the snapshot",line):
        if snapshot is not None:ambiguous=True
        else:snapshot=match[1]
       if witness is None and snapshot and line.startswith("{\"reason\":\"compiler-artifact\""):
        try:
         manifest=Path(json.loads(line)["manifest_path"]);witness=fresh.find_source(manifest,snapshot,tracked)
         say("Held snapshot witness "+json.dumps(witness,ensure_ascii=False))
        except (OSError,ValueError,KeyError,TypeError,json.JSONDecodeError):pass
      if child.poll() is not None:break
      if time.monotonic()>=deadline:
       say("Cargo deadline exceeded");return 124
      time.sleep(1)
    code=child.wait()
   finally:cleanup_child(child)
  with detail.open(encoding="utf-8",errors="replace") as stream:verdict=named_verdict(stream,code,config["laws"])
  with detail.open(encoding="utf-8",errors="replace") as stream:bound=source_binding(stream,snapshot)
  unchanged=all(hashlib.sha256((ROOT/path).read_bytes()).hexdigest()==sha for path,sha in tracked.items())
  held_unchanged=held_sources_unchanged(witness)
  passed=verdict and not ambiguous and witness is not None and snapshot==witness["snapshot"] and bound and unchanged and held_unchanged
  row={"version":1,"scope":args.scope,"laws":config["laws"],"passed":passed,"exitCode":code,"sourceWitness":witness,"scopedLiveSourcesUnchanged":unchanged,"scopedHeldSourcesUnchanged":held_unchanged,"command":cmd};result.write_text(json.dumps(row,ensure_ascii=False,indent=2)+"\n")
  say("Exact "+name+" "+("PASS" if passed else "UNVERIFIED OR FAILED"));return 0 if passed else code or 2
if __name__=="__main__":
 signal.signal(signal.SIGTERM,terminate)
 try:raise SystemExit(main())
 except KeyboardInterrupt:raise SystemExit(130)
