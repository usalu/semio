from pathlib import Path
from difflib import unified_diff

root = Path(__file__).resolve().parents[7]
base = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
paths = [base / "📮️dispatch-context/🦀️.rs", base / "🗃️io-and-retained-commands/🦀️.rs", base / "🧵️gestures/🦀️.rs"]
original = [(root / path).read_text() for path in paths]
def replace(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new)
a = replace(original[0], "    pub plan: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::BimPlanWindowConfig,", "    pub plan: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::BimPlanWindowConfig,\n    pub reference_plan: Option<semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::BimPlanWindowConfig>,")
a = replace(a, "            plan: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::from_snapshot(window_config),", "            plan: semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::from_snapshot(window_config),\n            reference_plan: None,")
a = replace(a, "    /// 🧰️ The context with the tool choices of the app config.", '''    /// 🪟️ Borrows the separately captured read-only plan without changing the addressed window.
    pub fn with_reference_plan(mut self, reference: Option<&semio_plugin::WindowConfigSnapshot>) -> Self {
        self.reference_plan = reference.map(|snapshot| plan::config::from_snapshot(Some(snapshot)));
        self
    }

    /// 🧰️ The context with the tool choices of the app config.''')
b = replace(original[1], "        ctx.gestures = Some(self.owner.clone());", "        ctx = ctx.with_reference_plan(input.context.and_then(|context| context.reference_window_config.as_ref()));\n        ctx.gestures = Some(self.owner.clone());")
needle = "        _ => None,\n    }\n}\n\n/// 🖱️ The pointer in the surface's own coordinates"
c = replace(original[2], needle, '''        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID => ctx.reference_plan.as_ref().and_then(|config| semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::active_view(snapshot, config)),
        _ => None,
    }
}

/// 🖱️ The pointer in the surface's own coordinates''')
patch=[]
for path,before,after in zip(paths,original,[a,b,c]):
    patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
Path(__file__).with_name("bim-sheet-reference.patch").write_text("".join(patch))
