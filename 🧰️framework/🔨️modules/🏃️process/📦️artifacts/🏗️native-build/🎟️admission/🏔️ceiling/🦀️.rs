//! 🏔️ Reads the declared memory floor of a compile unit from the native-build admission policy.
use semio_framework_schema_validator::PatternMatcher;
use serde_json::Value;
use std::sync::LazyLock;

mod history;
pub use history::{history_files,maximum_history_bytes,peak_megabytes,HistoryError};

static CEILING:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("compile unit schema"));
static SCHEMA_POST_LINK:LazyLock<String>=LazyLock::new(||{
    let schema:Value=serde_json::from_str(include_str!("../🛠️post-link/🧬️schema/🔣️.json")).expect("post-link schema");
    schema["definitions"]["PostLinkPolicyV1"]["const"]["target"].as_str().expect("post-link target").to_owned()
});

fn policy()->&'static Value{&CEILING["definitions"]["UnitCeilingPolicyV1"]["const"]}

static FAMILIES:LazyLock<Vec<PatternMatcher>>=LazyLock::new(||{
    policy()["families"].as_array().expect("compile families").iter().map(|family|{
        let pattern=family["pattern"].as_str().expect("compile family pattern");
        PatternMatcher::compile(&format!("^(?:{pattern})$")).expect("compile family matcher")
    }).collect()
});

/// 📜️ Checks the observed unit ceiling and learned peaks schema bytes against the schemas this executable was compiled from.
pub fn registry_matches(ceiling:&[u8],learned_peaks:&[u8])->bool{
    let same=|bytes:&[u8],authored:&Value|serde_json::from_slice::<Value>(bytes).is_ok_and(|schema|schema["definitions"]==authored["definitions"]);
    same(ceiling,&CEILING) && same(learned_peaks,&history::SCHEMA)
}

/// 🪚️ Whether a unit (`crate`, `target`) is on the carving list, by its own entry or by a family pattern: the broker never starts two of them at once.
pub fn carved(name:&str,target:&str)->bool{
    carved_for_lto(name,target,None)
}

/// 🧬️ Uses an LTO-specific carving only when the compiler profile does not exclude it.
pub fn carved_for_lto(name:&str,target:&str,lto:Option<&str>)->bool{
    let exact=policy()["carving"].as_array().is_some_and(|rows|rows.iter().any(|row|row["crate"]==name && row["target"]==target && !lto.is_some_and(|value|row["excludeLto"].as_array().is_some_and(|excluded|excluded.iter().any(|item|item==value)))));
    exact || policy()["families"].as_array().is_some_and(|rows|rows.iter().zip(FAMILIES.iter()).any(|(family,matcher)|family["target"]==target && matcher.is_match(name)))
}

/// 📏️ The compile budget in bytes of a unit key `<package>@<crate>|<target>|<profile>|<types>`: post-link, final (a linked crate type) or library class of the worker class.
pub fn budget_bytes(key:&str)->Option<u64>{
    let mut fields=key.split('|');
    let (_,target,_,types)=(fields.next()?,fields.next()?,fields.next()?,fields.next()?);
    let post=SCHEMA_POST_LINK.as_str();
    let kind=if target==post {"postLinkMegabytes"} else if types.split(',').any(|kind|matches!(kind,"cdylib"|"bin"|"dylib"|"staticlib")) {"finalMegabytes"} else {"libraryMegabytes"};
    policy()["classes"][policy()["workerClass"].as_str()?][kind].as_u64().map(|megabytes|megabytes*1048576)
}

/// 🎟️ Returns the exact reservation floor for a crate, target and artifact kind.
pub fn grant(unit:&str)->Option<u64>{
    let mut fields=unit.split('|');
    let name=fields.next().filter(|name|!name.is_empty())?;
    let target=fields.next().filter(|target|!target.is_empty())?;
    let budget=match fields.next()?{"final"=>"finalMegabytes","library"=>"libraryMegabytes",_=>return None};
    if fields.next().is_some(){return None;}
    let class=policy()["workerClass"].as_str()?;
    let exact=|list:&str|policy()[list].as_array()?.iter().find(|row|row["crate"]==name && row["target"]==target);
    let carving=exact("carving").or_else(||{
        policy()["families"].as_array()?.iter().zip(FAMILIES.iter()).find(|(family,matcher)|family["target"]==target && matcher.is_match(name)).map(|(family,_)|family)
    });
    let listed=carving.and_then(|row|row["budgetMegabytes"].as_u64()).unwrap_or(0);
    let link=exact("finalLinks").and_then(|row|row["grantMegabytes"].as_u64()).unwrap_or(0);
    Some(policy()["classes"][class][budget].as_u64()?.max(listed).max(link))
}

/// 📈️ Converts trusted comparable measurements into the authored variance allowance.
pub fn growth(peak:u64)->Option<u64>{
    let margin=history::setting("unitHistoryGrowthFactor").as_f64()?;
    let value=(peak as f64*margin).ceil();
    (value.is_finite() && value<=((1u64<<53)-1) as f64).then_some(value as u64)
}
