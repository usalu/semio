from pathlib import Path
import argparse
import json
import re
import sqlite3

parser = argparse.ArgumentParser(description="Check required Nest release sources before starting the compiler.")
parser.add_argument("source", type=Path)
parser.add_argument("--checkout-digest")
args = parser.parse_args()
source = args.source.resolve(strict=True)
if args.checkout_digest:
    snapshot = json.loads((source / ".snapshot.json").read_text())
    if snapshot.get("digest") != args.checkout_digest:
        parser.error("The managed checkout has a different digest")

os = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
spr = os / "📡️spr"
channel = spr / "🧵️channel"
plugin = os / "🔌️plugin"
document_staging = plugin / "🧵️instance/📄️docs/🦠️envelope/📥️staging"
render_projections = plugin / "🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs"
app_trait = plugin / "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs"
editor_surface = plugin / "📜️declaration/🪟️surface"
editor_trait = editor_surface / "✏️artifact-editor-trait/🦀️.rs"
repo_dev = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts")
tool_turns = plugin / "⏯️tool-run/🧵️instance"
typed_publication = plugin / "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
hub_spatial = Path("🌎️hub/🧩️compositions/🪺️nest/🗃️apps/🧊️3d")
app = Path("🧰️framework/🔨️modules/🧾️app-channel")
replication = Path("🧰️framework/🔨️modules/📡️replication")
replay = os / "🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe"
editor = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts")
subsets = Path("🏅️standards/🔖️1/🪆️subsets/✳️any")
planar = editor / "◻️2d" / subsets / "✏️editor"
spatial = editor / "🧊️3d" / subsets
inspector = "📌️panels/🔍️inspection/🦀️.rs"
checks = [
    ("SPR measurement export", spr / "🦀️.rs", r"pub use (?:crate::)?history::\{[^}]*\bmeasure_history_sealed\b", None),
    ("SPR canonical measurement", spr / "📜️history/🦀️.rs", r"pub async fn measure_history_sealed\(", None),
    ("Channel presence dependency", channel / "🦀️.rs", r"use semio_os_channel_presence as presence;", r'path\s*=\s*"👥️presence-roster/'),
    ("Causal transition comparison export", replication / "🔗️causal/📦️packages/🦀️rust/🦀️.rs", r"pub use [^;]*\bRetainedTransitionRowComparison\b[^;]*;", None),
    ("Scoped comparison owner", replication / "🔗️causal/transition-row-comparison.rs", r"pub struct ScopedTransitionRowComparison\b", None),
    ("Scoped comparison package mount", replication / "🔗️causal/📦️packages/🦀️rust/🦀️.rs", r'(?s)#\[path\s*=\s*"\.\./\.\./transition-row-comparison\.rs"\]\s*mod transition_row_comparison;.*?pub use transition_row_comparison::\{[^}]*\bScopedTransitionRowComparison\b[^}]*\};', None),
    ("Scoped comparison replication facet", replication / "📦️packages/🦀️rust/🦀️.rs", r'(?s)pub mod causal\s*\{.*?pub use semio_framework_replication_causal::\{[^}]*\bScopedTransitionRowComparison\b[^}]*\};', None),
    ("SPR causal facet", spr / "🦀️.rs", r"pub use protocol::causal;", None),
    ("Rust replay exchange", os / "🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🧾️replay/🦀️.rs", r"replay_coverage_turn", None),
    ("App channel replay client", app / "🧮️replay-coverage/client.ts", r"export class ReplayCoverageClient", None),
    ("App channel replay wire", app / "📜️replay-coverage-wire/🟦️.ts", r"export function encodeReplayEnvelope[\s\S]*export function decodeReplayEnvelope", None),
    ("Store replay candidate exports", replay / "🦀️.rs", r"pub use transition_candidate::\{TransitionCandidateResult, TransitionReplayCandidate\};", r"semio_os_spr::ids::EDIT_MAXIMUM_BYTES"),
    ("Store replay candidate scoped comparison", replay / "transition-candidate.rs", r"comparison: Option<semio_os_spr::causal::ScopedTransitionRowComparison>", None),
    ("Store backbone replay modules", os / "🏪️store/🔗️backbone/🦀️.rs", r"(?s)\A(?=.*\bpub mod replay_ordinary;)(?=.*\bpub mod replay_source;)(?=.*\bpub mod replay_large_source;)", None),
    ("ISO16757 draft editor workspace dependency", Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.toml"), r'\[workspace\.dependencies\.semio-s-artifact-norm-iso16757-draft-editor\]\s*path\s*=\s*"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✍️draft-editor/📦️packages/🦀️rust"', None),
    ("ISO16757 IFC transfer workspace dependency", Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.toml"), r'\[workspace\.dependencies\.semio-s-artifact-norm-iso16757-ifc-transfer\]\s*path\s*=\s*"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️ifc-transfer/📦️packages/🦀️rust"', None),
    ("Store member replay", os / "🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs", r"RetainedPersistedDocumentHydration", r"hydration\.open_from_head"),
    ("Store backbone message bound", os / "🏪️store/🔗️backbone/📤️atomic-actor-send.rs", r"super::super::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES", None),
    ("Planar typed geometry commit", planar / inspector, r'action == "change-stock" && matches!\(id, "width" \| "height"\)', None),
    ("Planar Curve keyboard target", planar / "🧭️dispatch/🦀️.rs", r'fn move_linear[\s\S]*?keys\.iter\(\)\.any\(\|id\| id == "linear:target"\)', None),
    ("Spatial typed geometry commit", spatial / "✏️editor" / inspector, r'action == "change-container"[^\n]*"width" \| "depth" \| "height"', None),
    ("Spatial borrowed preview", spatial / "👁️viewer/🖼️scene/🎨️paint/🦀️.rs", r"pub preview: &'a \[Placement3d\]", None),
    ("Archive initializer trait", plugin / "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs", r"(?s)fn build_original_archive_initializer\([^}]+ArtifactStoreReplayInitializer[^}]+::awaiting_envelope\(", None),
    ("Archive initializer ingress", document_staging / "🚪️ingress/🦀️.rs", r"A::build_original_archive_initializer\(actor, identity\.operation, identity\.generation\)", None),
    ("Archive progress qualification", document_staging / "🪜️maintenance-ladder/🦀️.rs", r"PluginLifecycleStep::Progress\(self::item\(\)\)", r"PluginLifecycleStep::Progress\(item\(\)\)"),
    ("Spatial default subset volume", spatial / "✏️editor/🧭️dispatch/🦀️.rs", r"Objective3d::SubsetSum && rules.target_volume.is_none\(\).*?subset_default_volume\(document\)", None),
    ("Spatial guarded subset objective", spatial / "🧬️schema/🔺️diff/⚙️rules/🦀️.rs", r"ObjectiveWithTarget\s*\{", None),
    ("Render snapshot generation", render_projections, r"render_snapshot_or\(tool_runs, tool_machines\.overlay_or\(snapshot\), child_composition\.child_content_generation\)", r"render_snapshot_or\(tool_runs, tool_machines\.overlay_or\(snapshot\)\)"),
    ("Render tool-run generation", render_projections, r"original_view_for\(view_state\.window_id\.as_deref\(\), child_composition\.child_content_generation\)", r"original_view_for\(view_state\.window_id\.as_deref\(\)\)"),
    ("Mounted refresh hook declaration", app_trait, r"(?s)fn mounted_ui_refresh_panel\(.*?fn take_mounted_ui_refresh_panel\(", None),
    ("Mounted refresh hook consumption", render_projections, r"(?s)A::mounted_ui_refresh_panel\(.*?A::take_mounted_ui_refresh_panel\(", None),
    ("Tool child key declaration", app_trait, r"fn tool_run_child_input_key\(", None),
    ("Tool child key editor declaration", editor_trait, r"fn tool_run_child_input_key\(", None),
    ("Tool child key editor forwarding", editor_surface / "🖊️editor-app/🦀️.rs", r"E::tool_run_child_input_key\(tool_id, snapshot\)", None),
    ("Tool child key initialization", tool_turns / "🚀️action-dispatch-and-start/🦀️.rs", r"(?s)restart_for_child_inputs:false.*?A::tool_run_child_input_key\(&tool_id, &base\).*?child_composition\.child_content_generation.*?restarting_child_inputs: false", None),
    ("Tool finalize child key borrowing", tool_turns / "🎟️job-admission-and-finalize-turn/🦀️.rs", r'(?s)let child_inputs = selected_entry!\(self.tool_runs\)\.and_then\(\|entry\| self.live_tool_run_child_inputs\(entry\)\);\s*let entry = selected_entry_required!\(self.tool_runs,"finalize"\)', None),
    ("Curve advance match arm delimiter", planar / "🎭️modes/✏️edit/🛠️tools/🪺️nest/🏃️job/🦀️.rs", r"(?s)Some\(advance_linear_solve\(job, QUANTA_PER_TICK.*?\}\)\),\s*_ => None", None),
    ("Spatial mesh child patterns allow scale", spatial / "🧬️schema/📸️snapshot/🦀️.rs", r"(?s)macro_rules! mesh_child_field.*?Self::MeshChild \{ child, \.\. \} => semio_framework_schema_composition::ChildFieldRefs::visit_child_field.*?if let Self::MeshChild \{ child, \.\. \} = self", r"Self::MeshChild \{ child \}"),
    ("Child-reading command editor declaration", editor_trait, r"fn command_reads_child_content\(", None),
    ("Browser site dispatch uses the witnessed candidate owner", repo_dev, r"(?s)routeNativeBrowserSiteV1\(.*?browser-site/🏗️run/🟦️\.ts", None),
    ("Child-reading command declaration and editor forwarding", editor_surface / "🖊️editor-app/🦀️.rs", r"E::command_reads_child_content\(verb\)", None),
    ("Child-reading command publication fence", typed_publication, r"child_frontier_stale\(A::command_reads_child_content\(&mounted.verb\), mounted.published_artifact, child_generation, self.child_composition.child_content_generation\)", None),
    ("Spatial assembly child-key hash dependency", editor / "🧊️3d/📦️packages/🦀️rust/Cargo.toml", r"semio-framework-hash = \{ workspace = true \}", None),
    ("Spatial app member bounds", editor / "🧊️3d/🦀️.rs", r"(?s)pub type Nest3dEditorApp = .*?ArtifactEditor>::Members.*?pub type Nest3dViewerApp = .*?ArtifactViewer>::Members.*?From<Nest3dEditorApp> \+ From<Nest3dViewerApp>", None),
    ("Spatial mounted editor member binding", hub_spatial / "✏️editor/🦀️.rs", r"pub use semio_s_artifact_nest_3d::Nest3dEditorApp;", None),
    ("Spatial mounted viewer member binding", hub_spatial / "👁️viewer/🦀️.rs", r"pub use semio_s_artifact_nest_3d::Nest3dViewerApp;", None),
    ("Spatial Pack metadata binds the framing and document schema", spatial / "🚪️io/💾️binary/📸️snapshot/🦀️.rs", r'(?s)fn authored_pack_protocol\(\).*?include_str!\("📡️\.protocol\.semio"\).*?include_str!\("\.\./\.\./\.\./🧬️schema/📸️snapshot/🔣️\.json"\)', None),
    ("Spatial snapshot exposes its owned SQLite codec", spatial / "🚪️io/💾️binary/📸️snapshot/🦀️.rs", r"(?s)fn sqlite_snapshot_codec\(\).*?ArtifactSqliteSnapshotOperations>::sqlite_codec\(\)", None),
    ("Spatial edit mode exposes Fill Remaining", spatial / "✏️editor/🎭️modes/✏️edit/🦀️.rs", r"tools:\s*\[[^\]]*nest::FILL_TOOL_ID", None),
    ("Spatial container dispatch owns no part reservations", spatial / "✏️editor/🧭️dispatch/🦀️.rs", r"CreateContainer \{[^}]*counterpart_sources: Vec::new\(\)", r"CreateContainer \{[^}]*reservations:"),
    ("Spatial container exchange owns no part reservations", spatial / "✏️editor/🔁️exchange/🦀️.rs", r"CreateContainer \{[^}]*counterpart_sources: Vec::new\(\)", r"CreateContainer \{[^}]*reservations:"),
]

for leaf in ("🧩️create-part", "🗑️delete-part", "📦️create-container", "🧹️delete-container"):
    checks.append((f"3D {leaf} inverse admission traits",
                   spatial / "🧬️schema/🧬️mutations" / leaf / "🦀️.rs",
                   r"ColdMutationKind<[^\n]*\nwhere Op: protocol::ColdMutation<[^\n]*\+ protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> \+ protocol::OpBinary", None))

failed = []
for label, path, required, prohibited in checks:
    file = source / path
    content = file.read_text() if file.is_file() else ""
    if not re.search(required, content) or (prohibited and re.search(prohibited, content)):
        failed.append(f"{label} missing or stale in {path}")
atomic = source / replication / "🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs"
if atomic.is_file():
    mount = re.search(r'#\[path\s*=\s*"([^"]+)"\]\s*pub mod inspection;', atomic.read_text())
    if mount and not (atomic.parent / mount.group(1)).is_file():
        failed.append(f"Atomic inspection has a missing source at {atomic.parent / mount.group(1)}")
for ddl in ('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql', '✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql'):
    with sqlite3.connect(":memory:") as db:
        try:
            db.executescript((source / ddl).read_text())
            objects = db.execute("SELECT type FROM sqlite_schema WHERE type <> 'table'").fetchall()
            if objects:
                failed.append(f"Snapshot requires a table-only schema in {ddl}")
        except (OSError, sqlite3.Error) as error:
            failed.append(f"Snapshot schema cannot be loaded in {ddl}: {error}")
if failed:
    parser.exit(1, "\n".join(failed) + "\n")
print(f"Verified {len(checks) + 3} Nest release source checks in {source}")
