"""Round 1 fix: `RasterConfig.filter_params` becomes `Option<DslValue>` (DslValue has no default), read through `filter_params()`."""
import pathlib

root = pathlib.Path(__file__).resolve().parents[7]
editor = next(root.glob("✏️s/🔌️plugins/*raster/🗿️artifacts/*raster/🏅️standards/*1/🪆️subsets/*any/✏️editor"))
value = "semio_framework_value::DslValue"

edits = {
    "🎚️config/🦀️.rs": [
        (f"    pub filter_params: {value},\n    #[dsl(block)]", f"    pub filter_params: Option<{value}>,\n    #[dsl(block)]"),
        (f"filter_params:{value}::Object(Vec::new())", f"filter_params:Some({value}::Object(Vec::new()))"),
        ("filter_params: self.filter_params.clone().unwrap_or_else(|| base.filter_params.clone()),", "filter_params: self.filter_params.clone().map(Some).unwrap_or_else(|| base.filter_params.clone()),"),
        ("filter_params: self.filter_params.as_ref().map(|_| base.filter_params.clone()),", "filter_params: self.filter_params.as_ref().map(|_| base.filter_params().clone()),"),
        ("if base.filter_params != *params {", "if base.filter_params() != params {"),
        ("params: base.filter_params.clone() })]", "params: base.filter_params().clone() })]"),
        ("/// 🌱️ The parameters a filter starts with", f"impl RasterConfig {{\n    /// 🌈️ The staged filter parameters.\n    pub fn filter_params(&self) -> &{value} {{\n        self.filter_params.as_ref().unwrap_or(&{value}::Null)\n    }}\n}}\n\n/// 🌱️ The parameters a filter starts with"),
    ],
    "🎚️config/📬️preparation/🦀️.rs": [("swap(&mut edit.params,&mut post.filter_params);", f"swap(&mut edit.params,post.filter_params.get_or_insert({value}::Null));")],
    "🫧️draft-preview/🦀️.rs": [("&config.filter_params) {", "config.filter_params()) {"), ("params: config.filter_params.clone() };", "params: config.filter_params().clone() };")],
    "📌️panels/🔍️inspection/🌈️operations/🦀️.rs": [("config.filter_params", "config.filter_params()"), ("&config.filter_params()", "config.filter_params()")],
    "🧰️scene-helpers/🦀️.rs": [("runtime.filter_params.get(", "runtime.filter_params().get(")],
    "🎮️commands/🌈️set-filter-kind/🦀️.rs": [("cfg.snapshot.filter_params.clone()", "cfg.snapshot.filter_params().clone()")],
    "🎮️commands/🌈️apply-filter/🦀️.rs": [("config.filter_params.clone();", "config.filter_params().clone();")],
    "🎮️commands/🎚️set-filter-parameter/🦀️.rs": [("&cfg.snapshot.filter_params)", "cfg.snapshot.filter_params())"), ("params == cfg.snapshot.filter_params {", "&params == cfg.snapshot.filter_params() {")],
    "🎮️commands/🔄️transform-image/🧪️tests/🦀️.rs": [("config.filter_params = options.params.clone();", "config.filter_params = Some(options.params.clone());")],
    "🎚️config/🧪️tests/🔬️unit/🦀️.rs": [("assert_eq!(next.filter_params, params);", "assert_eq!(next.filter_params(), &params);")],
    "📌️panels/🔍️inspection/🧪️tests/🎛️selection/🦀️.rs": [
        (f"filter_params: {value}::from(row[\"params\"].clone()),", f"filter_params: Some({value}::from(row[\"params\"].clone())),"),
    ],
}

for name, replacements in edits.items():
    path = editor / name
    text = path.read_text()
    for old, new in replacements:
        if old not in text:
            print(f"MISSING in {name}: {old[:80]}")
            continue
        text = text.replace(old, new)
    path.write_text(text)

print("left to check by reading: struct literals with `filter_params:` in the config unit test (line 73) and the inspection selection test (line 367)")
