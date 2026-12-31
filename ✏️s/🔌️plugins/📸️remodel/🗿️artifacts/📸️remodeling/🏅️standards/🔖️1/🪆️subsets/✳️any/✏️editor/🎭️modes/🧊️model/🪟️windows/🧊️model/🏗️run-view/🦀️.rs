//! 🏗️ Remodeling Model window — the way from pictures to a model: the Create model button with its preset choice, the steps,
//! progress, time and Pause and Cancel of a running reconstruction, and the judgement of its result with the next steps.

use semio_plugin::{BuiltNode, Locale, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::{advise, facts_of, verdict, Level};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_map, ui_value_text};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::{matching_preset, presets};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MeshSource, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::{refusal_of, RunEnding, ToolRunProgress, overall_percent, remaining_seconds, run_step, tool_run_format, ReconstructionRunCounter, ReconstructionRunReason, ToolRunState, ToolRunVerdict, RUN_ELAPSED_SECONDS_COUNTER, RUN_PERCENT_COUNTER, RUN_STEPS};
use semio_ui_contract::{Buildable, Emphasis, HasBase, HasChildren, HasStackLayout, SpaceToken, Trigger};

/// ⏯️ The run a window shows: its identity and state from the ledger, its progress while the run holds any, and what it
/// noted as it ended.
#[derive(Clone, Copy)]
pub struct RunState<'a> {
    pub tool_id: &'a str,
    pub state: ToolRunState,
    pub progress: Option<&'a ToolRunProgress>,
    pub ending: Option<RunEnding>,
}

/// 🏗️ The id of the reconstruction tool.
const TOOL_ID: &str = "reconstruction";

fn failed() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.run-view", "the reconstruction view could not be assembled")
}

fn say(locale: Locale, en: &str, de: &str) -> String {
    semio_plugin::surface_name(locale, en, de).to_string()
}

fn line(id: &str, message: impl AsRef<str>) -> UiAssemblyResult<BuiltNode> {
    semio_ui_contract::text(ui_label(message)?).try_id(format!("remodeling-run.{id}")).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

fn button(id: &str, label: String, command: &str, args: Option<(&'static str, &str)>, primary: bool) -> UiAssemblyResult<BuiltNode> {
    let args = args.map(|(key, value)| ui_value_text(value).and_then(|value| ui_value_map([(key, value)]))).transpose()?;
    let (action, args) = remodeling_action(command, args)?;
    let mut button = semio_ui_contract::button(ui_label(label)?).try_id(format!("remodeling-run.{id}")).map_err(|_| failed())?;
    if primary {
        button = button.emphasis(Emphasis::Strong);
    }
    match args {
        Some(args) => button.try_on_with(Trigger::Activate, action, args),
        None => button.try_on(Trigger::Activate, action),
    }
    .map_err(|_| failed())?
    .try_build()
    .map_err(|_| failed())
}

fn row(id: &str, children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut row = semio_ui_contract::row().wrap(true).gap(SpaceToken::Sm).try_id(format!("remodeling-run.{id}")).map_err(|_| failed())?;
    for child in children {
        row = row.try_child(child).map_err(|_| failed())?;
    }
    row.try_build().map_err(|_| failed())
}

/// ⏱️ `seconds` as `m:ss`.
pub fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// ⏳️ The share done, the time behind and, once it can be told, the time ahead, in one line.
pub fn progress_line(percent: u64, elapsed: u64, locale: Locale) -> String {
    let ahead = remaining_seconds(elapsed, percent).map(|seconds| {
        let minutes = seconds.div_ceil(60);
        if seconds < 60 { say(locale, "less than a minute left", "noch weniger als eine Minute") } else { say(locale, &format!("about {minutes} min left"), &format!("noch etwa {minutes} min")) }
    });
    let behind = say(locale, &format!("{percent} % · {} so far", clock(elapsed)), &format!("{percent} % · bisher {}", clock(elapsed)));
    ahead.map_or_else(|| behind.clone(), |ahead| format!("{behind} · {ahead}"))
}

/// 🕒️ What a preset takes for `pictures`: from the seconds per picture measured in the browser with 24 photos.
pub fn preset_duration(id: &str, pictures: usize, locale: Locale) -> String {
    let seconds = match id {
        "fast" => 5,
        "balanced" => 7,
        _ => 9,
    };
    let minutes = (pictures * seconds).div_ceil(60).max(1);
    say(locale, &format!("about {minutes} min"), &format!("etwa {minutes} min"))
}

/// 🎚️ One button per preset, the current one marked.
fn preset_row(scene: &RemodelingSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let current = matching_preset(&scene.params).map(|preset| preset.id);
    let presets = presets();
    let pictures = scene.streams.iter().map(|stream| stream.frames.len()).sum();
    let buttons = presets.iter().map(|preset| {
        let mark = if current.as_deref() == Some(preset.id.as_str()) { "✓ " } else { "" };
        let label = format!("{mark}{} ({})", say(locale, &preset.en, &preset.de), preset_duration(&preset.id, pictures, locale));
        button(&format!("preset.{}", preset.id), label, "applyPreset", Some(("preset", &preset.id)), false)
    });
    row("presets", buttons.collect::<UiAssemblyResult<Vec<_>>>()?)
}

/// 📸️ How to take pictures that reconstruct well.
pub fn capture_tips(locale: Locale) -> [String; 4] {
    [
        say(locale, "Walk all the way around the object and take 20 to 60 pictures.", "Ganz um das Objekt herumgehen und 20 bis 60 Bilder aufnehmen."),
        say(locale, "Let neighbouring pictures overlap by about two thirds.", "Benachbarte Bilder etwa zu zwei Dritteln überlappen lassen."),
        say(locale, "Keep them sharp: hold still, use even light, do not zoom.", "Scharf bleiben: ruhig halten, gleichmäßiges Licht, nicht zoomen."),
        say(locale, "Matt, textured surfaces work; shiny, clear or plain ones do not.", "Matte, strukturierte Flächen gelingen; glänzende, durchsichtige oder einfarbige nicht."),
    ]
}

fn counter(run: &RunState, index: u16) -> u64 {
    run.progress.and_then(|progress| progress.counters.iter().find(|counter| counter.counter == index)).map_or(0, |counter| counter.value)
}

fn step_line(run: &RunState, step: usize, locale: Locale) -> String {
    let of = |counted: ReconstructionRunCounter| counter(run, counted.index());
    let accepted = of(ReconstructionRunCounter::FramesAccepted);
    match step {
        0 => say(locale, &format!("{accepted} pictures read"), &format!("{accepted} Bilder gelesen")),
        1 => say(locale, "Looking for shared details", "Suche nach gemeinsamen Details"),
        2 => {
            let cameras = of(ReconstructionRunCounter::Cameras);
            say(locale, &format!("{cameras} of {accepted} cameras placed"), &format!("{cameras} von {accepted} Kameras eingeordnet"))
        }
        3 => {
            let points = of(ReconstructionRunCounter::DensePoints);
            say(locale, &format!("{points} surface points"), &format!("{points} Oberflächenpunkte"))
        }
        _ => say(locale, "Forming the surface", "Die Oberfläche entsteht"),
    }
}

/// 🪜️ The five steps on one line, each ticked, current or still to come.
pub fn stages_line(current: usize, complete: bool, locale: Locale) -> String {
    let marked = RUN_STEPS.iter().enumerate().map(|(index, (en, de))| {
        let mark = if index < current || complete { "✓" } else if index == current { "●" } else { "○" };
        format!("{mark} {}", say(locale, en, de))
    });
    marked.collect::<Vec<_>>().join("  ")
}

/// 🛑️ Why the run failed: the last step it rejected, with the words of its reason.
fn failure(run: &RunState, locale: Locale) -> Option<(ReconstructionRunReason, String)> {
    run.progress?.steps.iter().filter_map(|step| Some((step, ReconstructionRunReason::from_code(step.reason)?))).filter(|(_, reason)| reason.verdict() == ToolRunVerdict::Danger).last().map(|(step, reason)| {
        let template = reason.template().resolve(semio_ui_locale::Terminology::Native, locale).to_string();
        (reason, tool_run_format(&template, |name| name.parse::<usize>().ok().and_then(|index| step.args.get(index)).map(|arg| arg.to_plain_string())))
    })
}

/// 📣️ Localized refusal and recovery guidance with the calling surface’s failure heading.
pub(crate) fn fault_messages(run: &RunState, locale: Locale, title: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut nodes = vec![line("title", title)?];
    let failed_with = failure(run, locale);
    match run.ending.map_or_else(|| refusal_of(failed_with.as_ref().map(|(reason, _)| *reason), None), |ending| ending.refusal) {
        Some(refusal) => {
            for (index, (en, de)) in refusal.sentences().into_iter().enumerate() {
                let id = if index == 0 { "reason".to_string() } else { format!("tip.{index}") };
                nodes.push(line(&id, say(locale, &en, &de))?);
            }
        }
        None => {
            if let Some((_, words)) = failed_with {
                nodes.push(line("reason", words)?);
            }
        }
    }
    Ok(nodes)
}

/// ⏯️ A run that has not ended in three lines: the steps, what happens now with its share and times beside Pause and Cancel,
/// and the progress bar.
fn running(run: &RunState, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let (stage, completed, total) = run.progress.map_or((0, 0, None), |progress| (progress.stage, progress.completed, progress.total));
    let current = run_step(stage);
    let percent = counter(run, RUN_PERCENT_COUNTER).max(overall_percent(stage, completed, total));
    let timed = progress_line(percent, counter(run, RUN_ELAPSED_SECONDS_COUNTER), locale);
    let mut status = vec![line("current", format!("{} · {timed}", step_line(run, current, locale)))?];
    match run.state {
        ToolRunState::Paused => status.push(button("resume", say(locale, "Resume", "Fortsetzen"), "toolRunResume", None, true)?),
        ToolRunState::Complete => status.push(button("apply", say(locale, "Apply result", "Ergebnis übernehmen"), "toolRunFinalize", None, true)?),
        ToolRunState::Starting | ToolRunState::Running => status.push(button("pause", say(locale, "Pause", "Pause"), "toolRunPause", None, false)?),
        _ => {}
    }
    status.push(button("cancel", say(locale, "Cancel", "Abbrechen"), "toolRunAbort", None, false)?);
    Ok(vec![
        line("stages", stages_line(current, run.state == ToolRunState::Complete, locale))?,
        row("controls", status)?,
        semio_ui_contract::progress(percent as f64, ui_label(timed)?).total(100.0).try_id("remodeling-run.progress").map_err(|_| failed())?.try_build().map_err(|_| failed())?,
    ])
}

/// ⚖️ The judgement of the stored result in plain words, with what to photograph better.
fn judged(scene: &RemodelingSnapshot, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let facts = facts_of(scene);
    let Some(judgement) = verdict(&facts) else { return Ok(Vec::new()) };
    let headline = match judgement.level {
        Level::Good => say(locale, "Your model is ready. It looks good.", "Das Modell ist fertig. Es sieht gut aus."),
        Level::Fair => say(locale, "Your model is ready. Some parts may be weak.", "Das Modell ist fertig. Manche Teile können schwach sein."),
        Level::Poor => say(locale, "⚠️ The result is poor. Better pictures will help.", "⚠️ Das Ergebnis ist schwach. Bessere Bilder helfen."),
    };
    let (used, pictures, error) = (judgement.used, judgement.pictures, judgement.error_px);
    let around = judgement.orbit_share.map(|share| (share * 100.0).round());
    let measures = match locale {
        Locale::De => format!("{used} von {pictures} Bildern verwendet{} · mittlerer Fehler {} px", around.map_or_else(String::new, |share| format!(" · {share} % ringsum erfasst")), format!("{error:.1}").replace('.', ",")),
        _ => format!("{used} of {pictures} pictures used{} · average error {error:.1} px", around.map_or_else(String::new, |share| format!(" · {share} % of the way around"))),
    };
    let mut nodes = vec![line("verdict", format!("{headline} {measures}"))?];
    if let Some(advice) = advise(&facts).iter().find(|advice| advice.code != "all-good") {
        nodes.push(line("advice", say(locale, &advice.en, &advice.de))?);
    }
    Ok(nodes)
}

/// 🏗️ What the Model window says and offers about the reconstruction, above the view: nothing for a document without
/// pictures, the run while one is going, else the way to start one or the judgement of the one just applied.
pub fn run_view(scene: &RemodelingSnapshot, run: Option<RunState>, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    run_view_with_transaction(scene, run, locale, false)
}

/// 🚧️ Holds document edits while a streamed transaction is open.
pub fn run_view_with_transaction(scene: &RemodelingSnapshot, run: Option<RunState>, locale: Locale, open: bool) -> UiAssemblyResult<Vec<BuiltNode>> {
    if open {
        let pictures: usize = scene.streams.iter().map(|stream| stream.frames.len()).sum();
        let progress = line("importing", say(locale, &format!("Importing pictures… {pictures} ready so far."), &format!("Bilder werden importiert… bisher {pictures} bereit.")))?;
        let cancel = button("cancel-import", say(locale, "Cancel import", "Import abbrechen"), "importAbort", None, false)?;
        return Ok(vec![row("import", vec![progress, cancel])?]);
    }
    let run = run.filter(|run| run.tool_id == TOOL_ID);
    if scene.streams.is_empty() {
        return Ok(Vec::new());
    }
    let modelled = scene.results.mesh.source == MeshSource::Reconstructed;
    let create = |label: String| button("create", label, "toolRunStart", Some(("toolId", TOOL_ID)), true);
    let pictures: usize = scene.streams.iter().map(|stream| stream.frames.len()).sum();
    match run.map(|run| (run, run.state)) {
        Some((run, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete | ToolRunState::Finalizing)) => running(&run, locale),
        Some((_, ToolRunState::Aborting)) => Ok(vec![line("title", say(locale, "Cancelling…", "Wird abgebrochen…"))?]),
        Some((run, ToolRunState::Faulted)) => {
            let mut nodes = fault_messages(&run, locale, semio_plugin::surface_name(locale, "⚠️ No model could be created.", "⚠️ Es konnte kein Modell erstellt werden."))?;
            nodes.push(row("start", vec![create(say(locale, "Try again", "Erneut versuchen"))?])?);
            nodes.push(preset_row(scene, locale)?);
            Ok(nodes)
        }
        Some((_, ToolRunState::Finalized)) => {
            let mut nodes = judged(scene, locale)?;
            let next = [("export", say(locale, "Export", "Exportieren"), "remodeling.export"), ("edit", say(locale, "Edit", "Bearbeiten"), "remodeling.mesh")];
            let mut buttons = next.into_iter().map(|(id, label, tab)| button(id, label, "setActivePanelTab", Some(("tabId", tab)), id == "export")).collect::<UiAssemblyResult<Vec<_>>>()?;
            let finer = matching_preset(&scene.params).and_then(|preset| match preset.id.as_str() {
                "fast" => Some("balanced"),
                "balanced" => Some("detailed"),
                _ => None,
            });
            if let Some(finer) = finer {
                buttons.push(button("finer", say(locale, "Choose more detail", "Mehr Details wählen"), "applyPreset", Some(("preset", finer)), false)?);
            }
            buttons.push(button("again", say(locale, "Run again", "Erneut rechnen"), "toolRunStart", Some(("toolId", TOOL_ID)), false)?);
            buttons.push(button("close", say(locale, "Close", "Schließen"), "toolRunDismiss", None, false)?);
            nodes.push(row("next", buttons)?);
            Ok(nodes)
        }
        _ if modelled => Ok(Vec::new()),
        _ => Ok(vec![
            row("start", vec![line("ready", say(locale, &format!("{pictures} pictures are ready."), &format!("{pictures} Bilder sind bereit.")))?, create(say(locale, "Create model", "Modell erstellen"))?])?,
            preset_row(scene, locale)?,
        ]),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
