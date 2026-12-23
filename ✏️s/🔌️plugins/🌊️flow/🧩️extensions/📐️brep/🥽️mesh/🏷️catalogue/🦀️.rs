//! 🏷️ The presentation data of every Brep operator: names, summaries and channel names from the translations, icons and
//! short names from the catalogue.

use neural_engine::{ChannelSpec, OperatorInfo};
use semio_framework_pack_json::{self as json, Value as Json};
use std::sync::LazyLock;

/// 🌐️ The translations of every operator and channel.
pub const TRANSLATIONS: &str = include_str!("../../🌐️translations/🔣️.json");

fn parsed(text: &str) -> Json {
    json::parse(text, json::JsonMemberPolicy::Reject).expect("Brep metadata is valid JSON")
}

static NAMES: LazyLock<Json> = LazyLock::new(|| parsed(TRANSLATIONS));
static CATALOGUE: LazyLock<Json> = LazyLock::new(|| parsed(include_str!("../../🏷️catalogue/🔣️.json")));

fn text<'a>(value: &'a Json, path: &[&str]) -> Option<&'a str> {
    path.iter().try_fold(value, |value, key| value.get(key))?.as_str()
}

fn assign(target: &mut String, value: Option<&str>) {
    if let Some(value) = value {
        *target = value.to_string();
    }
}

fn channel(operator: &str, spec: &mut ChannelSpec) {
    let name = spec.name.clone();
    assign(&mut spec.full_name, text(&NAMES, &[operator, "channels", &name, "en"]));
    assign(&mut spec.code, text(&CATALOGUE, &["channels", &name, "code"]));
    assign(&mut spec.abbreviation, text(&CATALOGUE, &["channels", &name, "abbreviation"]));
}

/// 🪪️ Completes an operator declaration with its English names, summary, icon and short names.
pub fn describe(mut info: OperatorInfo) -> OperatorInfo {
    let operator = info.id.clone();
    assign(&mut info.name, text(&NAMES, &[&operator, "name", "en"]));
    assign(&mut info.summary, text(&NAMES, &[&operator, "summary", "en"]));
    assign(&mut info.icon, text(&CATALOGUE, &["operators", &operator, "icon"]));
    assign(&mut info.abbreviation, text(&CATALOGUE, &["operators", &operator, "abbreviation"]));
    for spec in info.inputs.iter_mut().chain(info.outputs.iter_mut()) {
        channel(&operator, spec);
    }
    info
}
