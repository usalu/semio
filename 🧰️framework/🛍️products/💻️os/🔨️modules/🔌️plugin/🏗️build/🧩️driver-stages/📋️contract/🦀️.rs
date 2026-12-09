//! 📋️ The closed contracts of the component driver: the explicit component invocation, the closed model/browser facet, its finite stage graph and the describe run over its three ports.
//! @see ../🧬️schema/🔣️.json

use crate::{Json, Refusal, Stop, Text};
use semio_plugin_describe_stage::Facet;

const USAGE: &str = "component --manifest <Cargo.toml> [--published-emitter <binarySha256:receiptSha256:indexSha256>] [--fresh-lane]";

/// 🧰️ The explicit component manifest, optional emitter pin selection and optional fresh Cargo lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation { pub manifest: String, pub published_emitter: Option<String>, pub fresh_lane: bool }

impl Invocation {
    pub fn json(&self) -> Json {
        Json::obj().with("manifest", Json::str(&self.manifest)).with_some("publishedEmitter", self.published_emitter.as_ref().map(Json::str)).with("freshLane", Json::Bool(self.fresh_lane))
    }
}

/// 🧰️ Reads the explicit component manifest, optional emitter pin and optional fresh Cargo lane.
pub fn component_invocation_arguments(args: &[String]) -> Result<Invocation, Refusal> {
    let usage = || Refusal::plain(USAGE, format!("Aufruf: {USAGE}"));
    let fresh_lane = args.last().is_some_and(|word| word == "--fresh-lane");
    let count = args.len() - usize::from(fresh_lane);
    let manifest = args.get(1).filter(|word| !word.is_empty());
    if args.first().map(String::as_str) != Some("--manifest") || manifest.is_none() || !(count == 2 || count == 4 && args[2] == "--published-emitter") { return Err(usage()); }
    Ok(Invocation { manifest: args[1].clone(), published_emitter: (count == 4).then(|| args[3].clone()), fresh_lane })
}

fn closed() -> Refusal { Refusal::plain("Closed model/browser stage facet required", "Geschlossene Modell-/Browser-Stufenfacette erforderlich") }

/// 🪜️ Reads the closed delivery facet `{version: 1, facet: "model"|"browser"}`.
pub fn read_facet(value: &Json) -> Result<Facet, Refusal> {
    let keys = value.entries();
    let version = value.get("version").and_then(Json::as_f64) == Some(1.0);
    let facet = match value.get("facet").and_then(Json::as_str) { Some("model") => Some(Facet::Model), Some("browser") => Some(Facet::Browser), _ => None };
    match facet { Some(facet) if version && keys.len() == 2 => Ok(facet), _ => Err(closed()) }
}

/// 🪜️ One stage of a component delivery and the stages it waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage { pub name: &'static str, pub after: &'static [&'static str] }

impl Stage {
    pub fn json(&self) -> Json { Json::obj().with("name", Json::str(self.name)).with("after", Json::arr(self.after.iter().map(|name| Json::str(*name)))) }
}

const BROWSER: [Stage; 7] = [
    Stage { name: "describe", after: &[] }, Stage { name: "model", after: &["describe"] }, Stage { name: "transpile", after: &[] }, Stage { name: "optimize", after: &["transpile", "model"] },
    Stage { name: "browser", after: &["model", "optimize"] }, Stage { name: "complete", after: &["model", "browser"] }, Stage { name: "discard", after: &["complete"] },
];
const MODEL: [Stage; 4] = [Stage { name: "describe", after: &[] }, Stage { name: "model", after: &["describe"] }, Stage { name: "complete", after: &["model"] }, Stage { name: "discard", after: &["complete"] }];

/// 🪜️ Copies the closed component delivery facet into the exact finite stage dependency graph.
pub fn component_stage_plan(value: &Json, deployable: bool) -> Result<Vec<Stage>, Refusal> {
    Ok(if read_facet(value)? == Facet::Browser && deployable { BROWSER.to_vec() } else { MODEL.to_vec() })
}

/// 🌐️ The three effects of one describe run, in the order they happen.
pub trait DescribePorts<T> {
    fn support(&mut self) -> Result<(), Stop>;
    fn prepare(&mut self) -> Result<(), Stop>;
    fn build(&mut self) -> Result<T, Stop>;
}

/// 🌐️ Publishes browser support before owner preparation and compilation of a describe selection; every step reports its progress and the run stops before the next step once cancelled.
pub fn run_component_describe<T>(value: &Json, ports: &mut dyn DescribePorts<T>, progress: &dyn Fn(&Text), cancelled: &dyn Fn() -> bool) -> Result<T, Stop> {
    let facet = read_facet(value)?;
    let step = |text: Text| if cancelled() { Err(Stop::Cancelled) } else { progress(&text); Ok(()) };
    if facet == Facet::Browser {
        step(Text::new("Publishing browser support", "Browser-Unterstützung wird veröffentlicht"))?;
        ports.support()?;
    }
    step(Text::new("Preparing the component owners", "Komponenteneigner werden vorbereitet"))?;
    ports.prepare()?;
    step(Text::new("Building the components", "Komponenten werden gebaut"))?;
    ports.build()
}
