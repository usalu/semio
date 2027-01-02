import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { build as factory } from "./parametric-factory-stage";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const commands=root+"🎮️commands/🦀️.rs", results=root+"🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs";
const pins=JSON.parse(readFileSync(new URL("./parametric-actions-pin.json", import.meta.url),"utf8"));
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("anchor drift: "+a);return s.replace(a,b)}
export function build(){
 const map=factory();
 for(const path of [commands,results]){const before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==pins[path])throw Error("preimage drift "+path);map.set(path,{before,after:before})}
 let c=map.get(commands)!.after;
 c=replace(c,'pub const EXPORT_RESULTS_ACTION_ID: &str = "export-results";',`pub const EXPORT_RESULTS_ACTION_ID: &str = "export-results";
pub const START_PARAMETRIC_RUNS_ACTION_ID: &str = "start-parametric-runs";
pub const ADVANCE_PARAMETRIC_RUN_ACTION_ID: &str = "advance-parametric-run";
pub const CANCEL_PARAMETRIC_RUNS_ACTION_ID: &str = "cancel-parametric-runs";
pub const APPLY_PARAMETRIC_VARIANT_ACTION_ID: &str = "apply-parametric-variant";
pub const DISCARD_PARAMETRIC_RUNS_ACTION_ID: &str = "discard-parametric-runs";`);
 c=replace(c,"    EXPORT_RESULTS_ACTION_ID,\n    APPLY_LIBRARY_BUNDLE_ACTION_ID,",`    EXPORT_RESULTS_ACTION_ID,
    START_PARAMETRIC_RUNS_ACTION_ID,
    ADVANCE_PARAMETRIC_RUN_ACTION_ID,
    CANCEL_PARAMETRIC_RUNS_ACTION_ID,
    APPLY_PARAMETRIC_VARIANT_ACTION_ID,
    DISCARD_PARAMETRIC_RUNS_ACTION_ID,
    APPLY_LIBRARY_BUNDLE_ACTION_ID,`);
 c=replace(c,"    APPLY_LIBRARY_BUNDLE_ACTION_ID,\n    COPY_ZONES_ACTION_ID,","    APPLY_LIBRARY_BUNDLE_ACTION_ID,\n    APPLY_PARAMETRIC_VARIANT_ACTION_ID,\n    COPY_ZONES_ACTION_ID,");
 c=replace(c,'    /// 🎁️ One library bundle set on the zones',`    #[dsl(key = "start-parametric-runs")]
    StartParametricRuns,
    #[dsl(key = "advance-parametric-run")]
    AdvanceParametricRun { resume: bool },
    #[dsl(key = "cancel-parametric-runs")]
    CancelParametricRuns { run: Option<u32> },
    #[dsl(key = "apply-parametric-variant")]
    ApplyParametricVariant { run: u32 },
    #[dsl(key = "discard-parametric-runs")]
    DiscardParametricRuns,
    /// 🎁️ One library bundle set on the zones`);
 c=replace(c,"            Self::ExportResults { .. } => EXPORT_RESULTS_ACTION_ID,",`            Self::ExportResults { .. } => EXPORT_RESULTS_ACTION_ID,
            Self::StartParametricRuns => START_PARAMETRIC_RUNS_ACTION_ID,
            Self::AdvanceParametricRun { .. } => ADVANCE_PARAMETRIC_RUN_ACTION_ID,
            Self::CancelParametricRuns { .. } => CANCEL_PARAMETRIC_RUNS_ACTION_ID,
            Self::ApplyParametricVariant { .. } => APPLY_PARAMETRIC_VARIANT_ACTION_ID,
            Self::DiscardParametricRuns => DISCARD_PARAMETRIC_RUNS_ACTION_ID,`);
 c=replace(c,"        Ok(match action {",`        let parametric_run = || -> Result<Option<u32>, Fault> {
            if field(args, "run").is_none() { return Ok(None); }
            let raw = field(args, "run").unwrap();
            let parsed = if let Some(text) = raw.as_str() {
                (text.len() <= 10 && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse::<u32>().ok()).flatten()
            } else {
                raw.as_f64().filter(|n| n.is_finite() && *n >= 0.0 && *n <= u32::MAX as f64 && n.fract() == 0.0).map(|n| n as u32)
            };
            parsed.map(Some).ok_or_else(|| super::refusal("energy.parametric.invalid-run", "Enter a whole run number.", "Geben Sie eine ganze Laufnummer ein."))
        };
        Ok(match action {`);
 c=replace(c,"            super::EXPORT_RESULTS_ACTION_ID => Command::ExportResults { format: text_or(\"format\", \"\") },",`            super::EXPORT_RESULTS_ACTION_ID => Command::ExportResults { format: text_or("format", "") },
            super::START_PARAMETRIC_RUNS_ACTION_ID => Command::StartParametricRuns,
            super::ADVANCE_PARAMETRIC_RUN_ACTION_ID => {
                if field(args, "resume").is_some() && flag(args, "resume") != Some(true) { return Err(super::refusal("energy.parametric.invalid-advance", "Continue requires resume.", "Fortsetzen erfordert resume.")); }
                Command::AdvanceParametricRun { resume: true }
            },
            super::CANCEL_PARAMETRIC_RUNS_ACTION_ID => Command::CancelParametricRuns { run: parametric_run()? },
            super::APPLY_PARAMETRIC_VARIANT_ACTION_ID => Command::ApplyParametricVariant { run: parametric_run()?.ok_or_else(|| super::refusal("energy.parametric.invalid-run", "Enter a whole run number.", "Geben Sie eine ganze Laufnummer ein."))? },
            super::DISCARD_PARAMETRIC_RUNS_ACTION_ID => Command::DiscardParametricRuns,`);
 map.get(commands)!.after=c;
 let r=map.get(results)!.after;
 const anchor='        action(EXPORT_ACTION_ID, "Export results",';
 const start=r.indexOf(anchor); if(start<0)throw Error("results anchor");
 const end=r.indexOf("\n    ]\n}",start);if(end<0)throw Error("results end");
 r=r.slice(0,end)+`
        action(editor_commands::START_PARAMETRIC_RUNS_ACTION_ID, "Start parametric runs", "Parameterläufe starten", ("Starts the planned runs.", "Startet die geplanten Läufe."), Vec::new()),
        action(editor_commands::ADVANCE_PARAMETRIC_RUN_ACTION_ID, "Continue parametric runs", "Parameterläufe fortsetzen", ("Continues the planned runs.", "Setzt die geplanten Läufe fort."), vec![ActionArgDef::text("resume", LocalizedLabel::native("Resume", "Fortsetzen"))]),
        action(editor_commands::CANCEL_PARAMETRIC_RUNS_ACTION_ID, "Cancel parametric runs", "Parameterläufe abbrechen", ("Cancels one or all remaining runs.", "Bricht einen oder alle ausstehenden Läufe ab."), vec![ActionArgDef::number("run", LocalizedLabel::native("Run number", "Laufnummer"))]),
        action(editor_commands::DISCARD_PARAMETRIC_RUNS_ACTION_ID, "Discard parametric runs", "Parameterläufe verwerfen", ("Discards settled runs.", "Verwirft abgeschlossene Läufe."), Vec::new()),
        { let mut a = ActionDefinition::bounded_catalog(editor_commands::APPLY_PARAMETRIC_VARIANT_ACTION_ID, LocalizedLabel::native("Apply parametric variant", "Parametervariante übernehmen"), ActionKind::Mutation).with_args(vec![ActionArgDef::number("run", LocalizedLabel::native("Run number", "Laufnummer")).required()]).describe(LocalizedLabel::native("Applies a finished variant.", "Übernimmt eine abgeschlossene Variante.")); a.semantics.execution.interactive_job = InteractiveJobClassification::Migrated; a },`+r.slice(end);
 map.get(results)!.after=r;
 return map
}
if(import.meta.main){const map=build(); console.log(JSON.stringify({files:map.size,outputs:[...map].map(([path,x])=>({path,sha256:createHash("sha256").update(x.after).digest("hex")}))}))}
