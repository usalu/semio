//! 🖼️ The image shards of a Cargo cache root and the recovery from a full image: which image holds a logical path, how large it is born and grown, the shard ledger, the image relief of a writer that meets `ENOSPC`, and the retries of the launcher around it.
//! Pure decisions are schema-first from `shards.json`; every effect (reclaim, sleep, snapshot prune, hdiutil) sits behind a port the Cargo session supplies.
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts
//! @see ../🧬️schema/shards.json

use semio_framework_image_detach as image_detach;
use semio_framework_repo_cargo_lanes::{bilingual, joined, utf16_cmp};
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_shard_growth as growth;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/shards.json")).expect("shards schema"));

/// 📜️ The authored shard protocol.
pub fn protocol() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }
/// 🪫️ The authored image relief protocol.
pub fn relief() -> &'static Value { &SCHEMA["definitions"]["Relief"]["const"] }
/// 🔁️ The authored recovery policy of the launcher.
pub fn recovery() -> &'static Value { &SCHEMA["definitions"]["Recovery"]["const"] }

fn number(source: &Value, name: &str) -> i64 { source[name].as_i64().unwrap_or_else(|| panic!("schema number {name}")) }
fn align() -> i64 { number(protocol(), "alignBytes") }
fn align_up(value: i64, unit: i64) -> i64 { (value + unit - 1).div_euclid(unit) * unit }
fn align_down(value: i64, unit: i64) -> i64 { value.div_euclid(unit) * unit }
fn utf16_len(text: &str) -> usize { text.encode_utf16().count() }
const UNBOUNDED: i64 = i64::MAX / 4;

fn platform_key(platform: &str) -> Option<&'static str> {
    match platform { "darwin" => Some("darwin"), _ => None }
}

/// 🧭️ The most bytes one image of a partition may have on a platform; 0 for a platform without images.
pub fn cap_bytes(platform: &str, maximum_image_bytes: Option<i64>) -> i64 {
    platform_key(platform).map_or(0, |key| number(&protocol()["maximumImageBytes"], key).min(maximum_image_bytes.unwrap_or(UNBOUNDED)))
}

/// 📏️ The bytes of a volume-scaled rule on a volume: its share in basis points within its minimum and maximum, the maximum when the volume is unknown.
pub fn volume_scaled_bytes(node: &Value, total_bytes: Option<i64>) -> i64 {
    let (high, low) = (number(node, "maximumBytes"), number(node, "minimumBytes"));
    total_bytes.filter(|total| *total > 0).map_or(high, |total| high.min(low.max(total * number(node, "basisPoints") / 10000)))
}

/// 🧱️ The free bytes the host keeps beside the images: the declared share of the volume, none while the volume is unknown.
pub fn host_floor_bytes(rule: &Rule) -> i64 { rule.volume_bytes.map_or(0, |total| volume_scaled_bytes(&protocol()["volume"]["hostFloor"], Some(total))) }

/// 💤️ The bytes the host keeps for swap beside the images: a multiple of its memory within the declared maximum, 0 while the memory is unknown.
pub fn swap_reserve_bytes(ram_bytes: Option<i64>) -> i64 {
    let node = &protocol()["volume"]["swapReserve"];
    ram_bytes.filter(|ram| *ram > 0).map_or(0, |ram| number(node, "maximumBytes").min(ram * number(node, "ramMultipleBasisPoints") / 10000))
}

/// 🧮️ The bytes all images of a volume may allocate together: its share within the limits, less the swap reserve, never below the declared minimum; the maximum while the volume is unknown.
pub fn image_budget_bytes(volume_bytes: Option<i64>, ram_bytes: Option<i64>) -> i64 {
    let node = &protocol()["volume"]["imageBudget"];
    let share = volume_scaled_bytes(node, volume_bytes);
    if volume_bytes.filter(|total| *total > 0).is_none() { share } else { number(node, "minimumBytes").max(share - swap_reserve_bytes(ram_bytes)) }
}

/// 🪫️ The bytes all images may allocate right now: the budget lowered to what the volume still holds beside the allocated images, less the host floor and the swap reserve, never below the declared minimum.
pub fn image_budget_now_bytes(volume_bytes: Option<i64>, ram_bytes: Option<i64>, allocated_bytes: i64, host_free_bytes: i64) -> i64 {
    let budget = image_budget_bytes(volume_bytes, ram_bytes);
    let Some(total) = volume_bytes.filter(|total| *total > 0) else { return budget };
    let floor = volume_scaled_bytes(&protocol()["volume"]["hostFloor"], Some(total));
    number(&protocol()["volume"]["imageBudget"], "minimumBytes").max(budget.min(allocated_bytes + host_free_bytes - floor - swap_reserve_bytes(ram_bytes)))
}

/// 🧭️ The most bytes one image of a rule may have: the platform maximum, the rule's own maximum and the share of its volume.
pub fn rule_cap_bytes(platform: &str, rule: &Rule) -> i64 {
    let scaled = rule.volume_bytes.map_or(UNBOUNDED, |total| volume_scaled_bytes(&protocol()["volume"]["imageMaximum"], Some(total)));
    cap_bytes(platform, rule.maximum_image_bytes).min(scaled)
}

/// 🧭️ Whether the platform can create, mount and retire shards.
pub fn supported(platform: &str) -> bool { platform_key(platform).is_some_and(|key| protocol()["lifecycle"][key]["kind"] != "unsupported") }

#[derive(Clone, Debug)]
enum Atom { Any, Set(Vec<(char, char)>, bool) }

/// 🔤️ An anchored key pattern of a shard root: the regular-expression subset the declared patterns use (literals, `.`, classes with ranges, `\d \w \s`, `? * + {n} {n,} {n,m}`); anything else is refused so a pattern never means something else than in the TypeScript.
#[derive(Clone, Debug)]
pub struct Pattern { steps: Vec<(Atom, usize, usize)> }

impl Pattern {
    /// 🔤️ Parses an anchored pattern.
    pub fn new(text: &str) -> Result<Pattern, String> {
        let chars: Vec<char> = text.chars().collect();
        if chars.len() < 2 || chars[0] != '^' || chars[chars.len() - 1] != '$' || chars[chars.len() - 2] == '\\' { return Err(format!("Anchored shard key pattern required: {text}")); }
        let unsupported = || format!("Supported shard key pattern required: {text}");
        let body = &chars[1..chars.len() - 1];
        let mut steps: Vec<(Atom, usize, usize)> = Vec::new();
        let mut at = 0;
        while at < body.len() {
            let atom = match body[at] {
                '\\' => { at += 1; Self::escape(*body.get(at).ok_or_else(unsupported)?).ok_or_else(unsupported)? }
                '[' => {
                    at += 1;
                    let negated = body.get(at) == Some(&'^');
                    if negated { at += 1; }
                    let mut ranges = Vec::new();
                    loop {
                        let current = *body.get(at).ok_or_else(unsupported)?;
                        if current == ']' { break; }
                        let low = if current == '\\' { at += 1; match Self::escape(*body.get(at).ok_or_else(unsupported)?).ok_or_else(unsupported)? { Atom::Set(found, false) if found.len() == 1 && found[0].0 == found[0].1 => found[0].0, Atom::Set(found, false) => { ranges.extend(found); at += 1; continue; } _ => return Err(unsupported()) } } else { current };
                        if body.get(at + 1) == Some(&'-') && body.get(at + 2).is_some_and(|next| *next != ']') {
                            let high = body[at + 2];
                            if high == '\\' || high < low { return Err(unsupported()); }
                            ranges.push((low, high));
                            at += 3;
                        } else { ranges.push((low, low)); at += 1; }
                    }
                    Atom::Set(ranges, negated)
                }
                '.' => Atom::Any,
                '(' | ')' | '|' | '^' | '$' | '{' | '}' | '*' | '+' | '?' | ']' => return Err(unsupported()),
                other => Atom::Set(vec![(other, other)], false),
            };
            at += 1;
            let (min, max) = match body.get(at) {
                Some('?') => { at += 1; (0, 1) }
                Some('*') => { at += 1; (0, usize::MAX) }
                Some('+') => { at += 1; (1, usize::MAX) }
                Some('{') => {
                    let close = body[at..].iter().position(|c| *c == '}').ok_or_else(unsupported)? + at;
                    let inner: String = body[at + 1..close].iter().collect();
                    at = close + 1;
                    let number = |text: &str| text.parse::<usize>().map_err(|_| unsupported());
                    match inner.split_once(',') { None => { let n = number(&inner)?; (n, n) } Some((low, "")) => (number(low)?, usize::MAX), Some((low, high)) => (number(low)?, number(high)?) }
                }
                _ => (1, 1),
            };
            if min > max { return Err(unsupported()); }
            steps.push((atom, min, max));
        }
        Ok(Pattern { steps })
    }

    fn escape(c: char) -> Option<Atom> {
        Some(match c {
            'd' => Atom::Set(vec![('0', '9')], false),
            'w' => Atom::Set(vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], false),
            's' => Atom::Set(vec![(' ', ' '), ('\t', '\r'), ('\u{a0}', '\u{a0}'), ('\u{feff}', '\u{feff}')], false),
            'n' => Atom::Set(vec![('\n', '\n')], false),
            't' => Atom::Set(vec![('\t', '\t')], false),
            c if c.is_ascii_alphanumeric() => return None,
            c => Atom::Set(vec![(c, c)], false),
        })
    }

    fn accepts(atom: &Atom, c: char) -> bool {
        match atom { Atom::Any => !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'), Atom::Set(ranges, negated) => ranges.iter().any(|(low, high)| (*low..=*high).contains(&c)) != *negated }
    }

    fn run(steps: &[(Atom, usize, usize)], text: &[char]) -> bool {
        let Some(((atom, min, max), rest)) = steps.split_first() else { return text.is_empty() };
        let mut count = 0;
        while count < text.len() && count < *max && Self::accepts(atom, text[count]) { count += 1; }
        (*min..=count).rev().any(|taken| Self::run(rest, &text[taken..]))
    }

    /// 🔎️ Whether the whole text matches.
    pub fn is_match(&self, text: &str) -> bool { Self::run(&self.steps, &text.chars().collect::<Vec<_>>()) }
}

/// 📐️ One root of a sharded partition: the logical directory whose matching children are the keys, and the working set of one key.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Root { pub prefix: String, pub pattern: String, pub need_bytes: i64 }

/// 📋️ The shard rule of a partition as its policy declares it; `enabled: false` keeps the partition one image.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rule {
    pub enabled: bool,
    #[serde(default)]
    pub maximum_image_bytes: Option<i64>,
    pub headroom_percent: i64,
    #[serde(default)]
    pub host_free_reserve_percent: Option<i64>,
    #[serde(default)]
    pub volume_bytes: Option<i64>,
    pub roots: Vec<Root>,
}

fn bounded(node: &Value, value: i64) -> bool { node["minimum"].as_i64().is_none_or(|low| value >= low) && node["maximum"].as_i64().is_none_or(|high| value <= high) }

fn prefix_valid(prefix: &str) -> bool {
    prefix.is_empty() || prefix.split('/').all(|part| part.starts_with(|c: char| c.is_ascii_alphanumeric()) && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
}

/// 🛑️ Refuses a rule whose roots overlap, whose patterns are not anchored supported expressions or that does not match its schema.
pub fn require_rule(value: &Value) -> Result<Rule, String> {
    let closed = || "Closed image shard rule required".to_owned();
    let rule: Rule = serde_json::from_value(value.clone()).map_err(|_| closed())?;
    let (shape, root) = (&SCHEMA["definitions"]["Rule"], &SCHEMA["definitions"]["Root"]);
    let ranged = bounded(&shape["properties"]["headroomPercent"], rule.headroom_percent)
        && rule.host_free_reserve_percent.is_none_or(|percent| bounded(&shape["properties"]["hostFreeReservePercent"], percent))
        && rule.volume_bytes.is_none_or(|bytes| bounded(&shape["properties"]["volumeBytes"], bytes))
        && rule.maximum_image_bytes.is_none_or(|bytes| bounded(&shape["properties"]["maximumImageBytes"], bytes))
        && (shape["properties"]["roots"]["minItems"].as_u64().unwrap_or(0)..=shape["properties"]["roots"]["maxItems"].as_u64().unwrap_or(u64::MAX)).contains(&(rule.roots.len() as u64))
        && rule.roots.iter().all(|row| bounded(&root["properties"]["needBytes"], row.need_bytes) && utf16_len(&row.prefix) <= 100 && prefix_valid(&row.prefix) && (1..=100).contains(&utf16_len(&row.pattern)));
    if !ranged { return Err(closed()); }
    let prefixes: Vec<Vec<&str>> = rule.roots.iter().map(|row| if row.prefix.is_empty() { Vec::new() } else { row.prefix.split('/').collect() }).collect();
    let patterns = rule.roots.iter().map(|row| Pattern::new(&row.pattern)).collect::<Result<Vec<_>, _>>()?;
    for (index, mine) in prefixes.iter().enumerate() {
        for (other, theirs) in prefixes.iter().enumerate() {
            if other != index && mine.len() <= theirs.len() && mine.iter().zip(theirs).all(|(left, right)| left == right) && (mine.len() == theirs.len() || patterns[index].is_match(theirs[mine.len()])) {
                return Err(format!("Disjoint shard roots required: {} and {}", rule.roots[index].prefix, rule.roots[other].prefix));
            }
        }
    }
    Ok(rule)
}

fn id_valid(id: &str) -> bool { (1..=12).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()) }

/// 🪪️ The image id of a key: the key itself when it is a short id, else `x` and the first characters of its SHA-256.
pub fn id_of(key: &str) -> String {
    if id_valid(key) { return key.to_owned(); }
    format!("{}{}", protocol()["hashedIdPrefix"].as_str().unwrap_or("x"), &sha256_hex(key.as_bytes())[..number(protocol(), "hashedIdCharacters") as usize])
}

fn segments_of(path: &str) -> Option<Vec<&str>> {
    let parts: Vec<&str> = if path.is_empty() { Vec::new() } else { path.split('/').collect() };
    if parts.iter().any(|part| part.is_empty() || *part == "." || *part == ".." || part.contains(['\\', '\0'])) { None } else { Some(parts) }
}

/// 🔑️ The shard a logical path belongs to: the root, the key and its image id.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyHit { pub root: usize, pub key: String, pub id: String }

/// 🔑️ The shard key of a logical path below the mount of the home image; `None` keeps the path in the home image.
pub fn key_of(roots: &[Root], path: &str) -> Option<KeyHit> {
    let parts = segments_of(path)?;
    roots.iter().enumerate().find_map(|(root, declared)| {
        let prefix: Vec<&str> = if declared.prefix.is_empty() { Vec::new() } else { declared.prefix.split('/').collect() };
        (parts.len() > prefix.len() && prefix.iter().zip(&parts).all(|(left, right)| left == right) && Pattern::new(&declared.pattern).is_ok_and(|pattern| pattern.is_match(parts[prefix.len()])))
            .then(|| KeyHit { root, key: parts[prefix.len()].to_owned(), id: id_of(parts[prefix.len()]) })
    })
}

/// 📏️ The smallest capacity a key's image is born with: its working set plus headroom, aligned up, never below the protocol minimum.
pub fn want_bytes(headroom_percent: i64, need_bytes: i64) -> i64 {
    number(protocol(), "minimumImageBytes").max(align_up(need_bytes * (100 + headroom_percent) / 100, align()))
}

/// 📐️ The capacity a shard is born with when its working set is known, never above the cap.
pub fn sized_bytes(platform: &str, rule: &Rule, need_bytes: i64, measured_bytes: Option<i64>) -> i64 {
    align_down(rule_cap_bytes(platform, rule), align()).min(want_bytes(rule.headroom_percent, need_bytes.max(measured_bytes.unwrap_or(0))))
}

/// 📈️ The capacity an image grows to, or `None` when it stays.
pub fn grow_target(platform: &str, rule: &Rule, capacity_bytes: i64, used_bytes: i64, measured_bytes: Option<i64>, host_free_bytes: i64, budget_room_bytes: Option<i64>) -> Option<i64> {
    let peak = used_bytes.max(measured_bytes.unwrap_or(0));
    if peak * 100 < capacity_bytes * number(protocol(), "growAtPercent") { return None; }
    let room = align_down((host_free_bytes - host_floor_bytes(rule)).max(0), align());
    let budget = budget_room_bytes.map_or(UNBOUNDED, |left| capacity_bytes + align_down(left.max(0), align()));
    let target = align_down(rule_cap_bytes(platform, rule), align()).min(want_bytes(rule.headroom_percent, peak)).min(room).min(budget);
    (target > capacity_bytes).then_some(target)
}

/// 🧾️ One live shard of the ledger.
#[derive(Clone, Debug, PartialEq)]
pub struct Record { pub id: String, pub key: String, pub root: i64, pub path: String, pub capacity_bytes: i64 }

/// 🧮️ The bytes the live shards of one root (or of all roots) declare in all.
pub fn committed_bytes(live: &BTreeMap<String, Record>, root: Option<i64>) -> i64 { live.values().filter(|record| root.is_none_or(|wanted| record.root == wanted)).map(|record| record.capacity_bytes).sum() }

/// 🧱️ Why nothing can be born.
pub type Refusal = &'static str;

/// 📏️ The capacity a shard is born with, or the reason it cannot be born.
pub fn capacity(platform: &str, rule: &Rule, need_bytes: i64, host_free_bytes: i64, budget_room_bytes: Option<i64>, host_room_bytes: Option<i64>) -> Result<i64, Refusal> {
    let cap = align_down(rule_cap_bytes(platform, rule), align());
    let want = want_bytes(rule.headroom_percent, need_bytes);
    if want > cap { return Err("cap"); }
    let room = align_down((host_free_bytes - host_floor_bytes(rule)).max(0), align());
    if room < want { return Err("host-free"); }
    let budget = budget_room_bytes.map_or(UNBOUNDED, |left| align_down(left.max(0), align()));
    if budget < want { return Err("budget"); }
    let host = host_room_bytes.map_or(UNBOUNDED, |left| align_down(left.max(0), align()));
    if host < want { Err("commitment") } else { Ok(cap.min(room).min(budget).min(host)) }
}

/// 🎯️ The decision for one logical path.
#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    Home,
    Existing { id: String, key: String, root: usize, capacity_bytes: i64 },
    Birth { id: String, key: String, root: usize, capacity_bytes: i64 },
    Refused { id: String, key: String, root: usize, reason: Refusal },
}

impl Decision {
    /// 🧾️ The decision as the JSON the TypeScript decision has.
    pub fn to_json(&self) -> Value {
        match self {
            Decision::Home => serde_json::json!({"kind": "home"}),
            Decision::Existing { id, key, root, capacity_bytes } => serde_json::json!({"kind": "existing", "id": id, "key": key, "root": root, "capacityBytes": capacity_bytes}),
            Decision::Birth { id, key, root, capacity_bytes } => serde_json::json!({"kind": "birth", "id": id, "key": key, "root": root, "capacityBytes": capacity_bytes}),
            Decision::Refused { id, key, root, reason } => serde_json::json!({"kind": "refused", "id": id, "key": key, "root": root, "reason": reason}),
        }
    }
}

/// 🎯️ What decides which image holds a path.
pub struct Selection<'a> { pub rule: &'a Rule, pub platform: &'a str, pub live: &'a BTreeMap<String, Record>, pub path: &'a str, pub host_free_bytes: i64, pub budget_bytes: Option<i64>, pub host_room_bytes: Option<i64> }

/// 🎯️ Decides which image holds a logical path: the home image, an existing shard, a shard to birth or a refusal.
pub fn select(input: &Selection) -> Decision {
    if !input.rule.enabled || !supported(input.platform) { return Decision::Home; }
    let Some(found) = key_of(&input.rule.roots, input.path) else { return Decision::Home };
    let KeyHit { root, key, id } = found;
    if let Some(record) = input.live.get(&id) {
        return if record.key == key { Decision::Existing { id, key, root, capacity_bytes: record.capacity_bytes } } else { Decision::Refused { id, key, root, reason: "id-collision" } };
    }
    if input.live.len() as i64 >= number(protocol(), "maximumShards") { return Decision::Refused { id, key, root, reason: "shard-limit" }; }
    let room = input.budget_bytes.map(|budget| budget - committed_bytes(input.live, Some(root as i64)));
    match capacity(input.platform, input.rule, input.rule.roots[root].need_bytes, input.host_free_bytes, room, input.host_room_bytes) {
        Ok(capacity_bytes) => Decision::Birth { id, key, root, capacity_bytes },
        Err(reason) => Decision::Refused { id, key, root, reason },
    }
}

/// 📜️ One event of the shard ledger.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Born { id: String, key: String, root: i64, path: String, capacity_bytes: i64, at_ms: i64 },
    Grown { id: String, capacity_bytes: i64, at_ms: i64 },
    Shrunk { id: String, capacity_bytes: i64, at_ms: i64 },
    Retired { id: String, at_ms: i64 },
}

fn whole(value: Option<&Value>) -> Option<i64> { value.and_then(|number| number.as_i64().or_else(|| number.as_f64().filter(|float| float.fract() == 0.0).map(|float| float as i64))) }

impl Event {
    /// ✅️ The event of a JSON value when it is closed and within its schema, as `validateJsonSchemaSubset` of the TypeScript decides.
    pub fn from_value(value: &Value) -> Option<Event> {
        let object = value.as_object()?;
        let kind = object.get("type")?.as_str()?;
        let wanted: &[&str] = match kind { "born" => &["type", "id", "key", "root", "path", "capacityBytes", "atMs"], "grown" | "shrunk" => &["type", "id", "capacityBytes", "atMs"], "retired" => &["type", "id", "atMs"], _ => return None };
        if object.len() != wanted.len() || !wanted.iter().all(|name| object.contains_key(*name)) { return None; }
        let id = object.get("id")?.as_str().filter(|text| id_valid(text))?.to_owned();
        let at_ms = whole(object.get("atMs")).filter(|ms| *ms >= 0)?;
        let capacity = || whole(object.get("capacityBytes")).filter(|bytes| *bytes >= number(protocol(), "minimumImageBytes"));
        Some(match kind {
            "born" => Event::Born {
                id,
                key: object.get("key")?.as_str().filter(|text| (1..=100).contains(&utf16_len(text)))?.to_owned(),
                root: whole(object.get("root")).filter(|root| (0..=7).contains(root))?,
                path: object.get("path")?.as_str().filter(|text| (1..=200).contains(&utf16_len(text)))?.to_owned(),
                capacity_bytes: capacity()?,
                at_ms,
            },
            "grown" => Event::Grown { id, capacity_bytes: capacity()?, at_ms },
            "shrunk" => Event::Shrunk { id, capacity_bytes: capacity()?, at_ms },
            _ => Event::Retired { id, at_ms },
        })
    }

    /// ✍️ The one JSON line of the event with the key order of the TypeScript ledger.
    pub fn line(&self) -> String {
        let text = |value: &str| serde_json::to_string(value).expect("string");
        match self {
            Event::Born { id, key, root, path, capacity_bytes, at_ms } => format!("{{\"type\":\"born\",\"id\":{},\"key\":{},\"root\":{root},\"path\":{},\"capacityBytes\":{capacity_bytes},\"atMs\":{at_ms}}}", text(id), text(key), text(path)),
            Event::Grown { id, capacity_bytes, at_ms } => format!("{{\"type\":\"grown\",\"id\":{},\"capacityBytes\":{capacity_bytes},\"atMs\":{at_ms}}}", text(id)),
            Event::Shrunk { id, capacity_bytes, at_ms } => format!("{{\"type\":\"shrunk\",\"id\":{},\"capacityBytes\":{capacity_bytes},\"atMs\":{at_ms}}}", text(id)),
            Event::Retired { id, at_ms } => format!("{{\"type\":\"retired\",\"id\":{},\"atMs\":{at_ms}}}", text(id)),
        }
    }
}

/// 🧮️ Folds the event log into the live shards: a repeated birth of the same key is idempotent, a different key under a live id and a retirement of an unknown id are errors.
pub fn fold(events: &[Event]) -> Result<BTreeMap<String, Record>, String> {
    let mut live: BTreeMap<String, Record> = BTreeMap::new();
    for event in events {
        match event {
            Event::Born { id, key, root, path, capacity_bytes, .. } => match live.get(id) {
                Some(before) if before.key != *key => return Err(format!("Image shard id {id} belongs to {}", before.key)),
                Some(_) => {}
                None => { live.insert(id.clone(), Record { id: id.clone(), key: key.clone(), root: *root, path: path.clone(), capacity_bytes: *capacity_bytes }); }
            },
            Event::Grown { id, capacity_bytes, .. } => { let before = live.get_mut(id).ok_or_else(|| format!("Live image shard required to grow {id}"))?; if *capacity_bytes > before.capacity_bytes { before.capacity_bytes = *capacity_bytes; } }
            Event::Shrunk { id, capacity_bytes, .. } => { let before = live.get_mut(id).ok_or_else(|| format!("Live image shard required to shrink {id}"))?; if *capacity_bytes < before.capacity_bytes { before.capacity_bytes = *capacity_bytes; } }
            Event::Retired { id, .. } => { if live.remove(id).is_none() { return Err(format!("Live image shard required to retire {id}")); } }
        }
    }
    Ok(live)
}

/// ✍️ What a birth is validated against.
pub struct Birth<'a> { pub rule: &'a Rule, pub platform: &'a str, pub live: &'a BTreeMap<String, Record>, pub key: &'a str, pub root: usize, pub capacity_bytes: i64, pub at_ms: i64, pub budget_bytes: Option<i64>, pub host_room_bytes: Option<i64> }

/// 🧭️ The logical mount path of a key below the home mount: the prefix of its root and the key.
pub fn path_of(rule: &Rule, root: usize, key: &str) -> Result<String, String> {
    let declared = rule.roots.get(root).ok_or_else(|| "Declared shard root required".to_owned())?;
    Ok(if declared.prefix.is_empty() { key.to_owned() } else { format!("{}/{key}", declared.prefix) })
}

/// ✍️ Validates a birth against the live shards and the rule and answers the event.
pub fn born_event(input: &Birth) -> Result<Event, String> {
    let id = id_of(input.key);
    let declared = input.rule.roots.get(input.root).filter(|root| Pattern::new(&root.pattern).is_ok_and(|pattern| pattern.is_match(input.key)));
    if declared.is_none() { return Err(format!("Shard key of a declared root required: {}", input.key)); }
    if input.live.contains_key(&id) { return Err(format!("Image shard {id} is live already")); }
    if input.live.len() as i64 >= number(protocol(), "maximumShards") { return Err("Image shard limit reached".into()); }
    if input.capacity_bytes % align() != 0 || input.capacity_bytes < number(protocol(), "minimumImageBytes") || input.capacity_bytes > rule_cap_bytes(input.platform, input.rule) { return Err(format!("Image shard capacity within the cap required: {}", input.capacity_bytes)); }
    if input.budget_bytes.is_some_and(|budget| committed_bytes(input.live, Some(input.root as i64)) + input.capacity_bytes > budget) { return Err(format!("Image shard capacity within the commitment budget required: {}", input.capacity_bytes)); }
    if input.host_room_bytes.is_some_and(|room| input.capacity_bytes > room) { return Err(format!("Image shard capacity within the host commitment budget required: {}", input.capacity_bytes)); }
    Ok(Event::Born { id, key: input.key.to_owned(), root: input.root as i64, path: path_of(input.rule, input.root, input.key)?, capacity_bytes: input.capacity_bytes, at_ms: input.at_ms })
}

/// 📖️ Reads the event log of a partition; a torn last line (a crash during an append) is ignored, anything else invalid is an error.
pub fn read_ledger(directory: &Path) -> Result<Vec<Event>, String> {
    let text = match std::fs::read_to_string(directory.join(protocol()["ledgerFile"].as_str().unwrap_or(""))) { Ok(text) => text, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()), Err(error) => return Err(error.to_string()) };
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines.pop();
    let lines: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    if lines.len() as i64 > number(protocol(), "maximumLedgerEvents") { return Err("Image shard ledger exceeds its bound".into()); }
    lines.into_iter().map(|line| serde_json::from_str::<Value>(line).map_err(|error| error.to_string()).and_then(|value| Event::from_value(&value).ok_or_else(|| "Closed image shard event required".to_owned()))).collect()
}

/// ✍️ Appends one event as one line with one write and syncs it.
pub fn append_event(directory: &Path, event: &Event) -> Result<(), String> {
    use std::io::Write;
    let line = format!("{}\n", event.line());
    if line.len() as i64 > number(protocol(), "maximumLedgerLineBytes") { return Err("Image shard event exceeds its line bound".into()); }
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut file = std::fs::OpenOptions::new().append(true).create(true).open(directory.join(protocol()["ledgerFile"].as_str().unwrap_or(""))).map_err(|error| error.to_string())?;
    file.write_all(line.as_bytes()).and_then(|()| file.sync_all()).map_err(|error| error.to_string())
}

/// 🗂️ The path flavor a layout is computed for, so a Windows layout can be computed and tested on any host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor { Posix, Win32 }

impl Flavor {
    /// 🗂️ The flavor of the running host.
    pub fn host() -> Flavor { if cfg!(windows) { Flavor::Win32 } else { Flavor::Posix } }
    /// 🗂️ The flavor a TypeScript vector names.
    pub fn named(name: &str) -> Flavor { if name == "win32" { Flavor::Win32 } else { Flavor::Posix } }
    fn separator(self) -> char { if self == Flavor::Win32 { '\\' } else { '/' } }
    fn join(self, parts: &[&str]) -> String {
        let separator = self.separator();
        let mut out = String::new();
        for part in parts.iter().filter(|part| !part.is_empty()) {
            let part = if self == Flavor::Win32 { part.replace('/', "\\") } else { (*part).to_owned() };
            if !out.is_empty() && !out.ends_with(separator) { out.push(separator); }
            out.push_str(if out.ends_with(separator) { part.trim_start_matches(separator) } else { &part });
        }
        out
    }
}

/// 🗂️ Where one image lives: its directory, backing, receipt, the logical mount point inside the home mount and the lease resource that guards it alone.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout { pub id: String, pub key: Option<String>, pub directory: String, pub image: String, pub receipt: String, pub mount_point: String, pub lease_resource: String }

impl Layout {
    /// 🗂️ The backing file as a path.
    pub fn image_path(&self) -> PathBuf { PathBuf::from(&self.image) }
    /// 🗂️ The mount point as a path.
    pub fn mount_path(&self) -> PathBuf { PathBuf::from(&self.mount_point) }
}

/// 🏠️ The layout of the home image of a partition directory.
pub fn home_layout(directory: &str, flavor: Flavor) -> Layout {
    let p = protocol();
    Layout { id: "home".into(), key: None, directory: directory.to_owned(), image: flavor.join(&[directory, p["imageName"].as_str().unwrap_or("")]), receipt: flavor.join(&[directory, "image.json"]), mount_point: flavor.join(&[directory, p["mountDirectory"].as_str().unwrap_or("")]), lease_resource: format!("{}{directory}", p["leasePrefix"].as_str().unwrap_or("")) }
}

/// 🧩️ The layout of one shard: its mount point is the logical path of its key, so every path below it keeps its length and meaning.
pub fn shard_layout(directory: &str, record: &Record, flavor: Flavor) -> Layout {
    let p = protocol();
    let own = flavor.join(&[directory, p["directory"].as_str().unwrap_or(""), &record.id]);
    let mut mount = vec![directory, p["mountDirectory"].as_str().unwrap_or("")];
    mount.extend(record.path.split('/'));
    Layout { id: record.id.clone(), key: Some(record.key.clone()), image: flavor.join(&[&own, p["imageName"].as_str().unwrap_or("")]), receipt: flavor.join(&[&own, p["receiptName"].as_str().unwrap_or("")]), mount_point: flavor.join(&mount), lease_resource: format!("{}{own}", p["leasePrefix"].as_str().unwrap_or("")), directory: own }
}

/// 🗂️ Every image of a partition, home first, then the live shards by id.
pub fn layouts(directory: &str, live: &BTreeMap<String, Record>, flavor: Flavor) -> Vec<Layout> {
    let mut rows: Vec<&Record> = live.values().collect();
    rows.sort_by(|left, right| utf16_cmp(&left.id, &right.id));
    std::iter::once(home_layout(directory, flavor)).chain(rows.into_iter().map(|record| shard_layout(directory, record, flavor))).collect()
}

/// 🧲️ The live shards of a partition directory as their layouts, read from its ledger.
pub fn live_layouts(directory: &Path) -> Result<Vec<Layout>, String> {
    Ok(layouts(&directory.to_string_lossy(), &fold(&read_ledger(directory)?)?, Flavor::host()).split_off(1))
}

/// 🔗️ Whether a path below the home mount of a partition is exactly the mount point of one of its live shards.
pub fn mount_point_of_shard(directory: &Path, path: &Path) -> bool { live_layouts(directory).is_ok_and(|rows| rows.iter().any(|layout| layout.mount_path() == path)) }

/// 📏️ What the path budget of one shard says: the longest path it owns, the longest partition directory that still fits and whether it does.
#[derive(Clone, Debug, PartialEq)]
pub struct PathBudget { pub longest: usize, pub maximum_directory_characters: i64, pub fits: bool }

/// 📏️ Whether every path a shard owns stays within the path budget.
pub fn path_budget(directory: &str, id: &str, flavor: Flavor) -> PathBudget {
    let p = protocol();
    let (image, receipt, ledger) = (p["imageName"].as_str().unwrap_or(""), p["receiptName"].as_str().unwrap_or(""), p["ledgerFile"].as_str().unwrap_or(""));
    let shards = p["directory"].as_str().unwrap_or("");
    let owned = [flavor.join(&[directory, shards, id, image]), flavor.join(&[directory, shards, id, receipt]), flavor.join(&[directory, ledger])];
    let longest = owned.iter().map(|value| utf16_len(value)).max().unwrap_or(0);
    let suffix = [image, receipt].iter().map(|name| utf16_len(&flavor.join(&[shards, id, name]))).max().unwrap_or(0).max(utf16_len(ledger)) + 1;
    let budget = number(p, "pathBudgetCharacters");
    PathBudget { longest, maximum_directory_characters: budget - suffix as i64, fits: longest as i64 <= budget }
}

/// 🧭️ The partition directory that holds a path: the nearest ancestor `m` whose parent carries a shard ledger.
pub fn partition_of(path: &Path) -> Option<PathBuf> {
    let mount = protocol()["mountDirectory"].as_str().unwrap_or("m");
    let ledger = protocol()["ledgerFile"].as_str().unwrap_or("");
    let mut at = path;
    while let Some(parent) = at.parent() {
        if at.file_name().is_some_and(|name| name == mount) && std::fs::symlink_metadata(parent.join(ledger)).is_ok_and(|facts| facts.is_file()) { return Some(parent.to_path_buf()); }
        at = parent;
    }
    None
}

/// 📊️ What one image of the partition holds right now.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure { pub id: String, pub volume: String, pub capacity_bytes: i64, pub used_bytes: i64, pub allocated_bytes: i64, pub host_free_bytes: i64 }

/// 📊️ The partition seen as one.
#[derive(Clone, Debug, PartialEq)]
pub struct Aggregate { pub shards: usize, pub capacity_bytes: i64, pub used_bytes: i64, pub allocated_bytes: i64, pub slack_bytes: i64, pub free_bytes: i64, pub host_free_bytes: i64, pub rows: Vec<(String, i64)> }

impl Aggregate {
    /// 🧾️ The aggregate as the JSON the TypeScript aggregate has.
    pub fn to_json(&self) -> Value {
        serde_json::json!({"shards": self.shards, "capacityBytes": self.capacity_bytes, "usedBytes": self.used_bytes, "allocatedBytes": self.allocated_bytes, "slackBytes": self.slack_bytes, "freeBytes": self.free_bytes, "hostFreeBytes": self.host_free_bytes, "rows": self.rows.iter().map(|(id, free)| serde_json::json!({"id": id, "freeBytes": free})).collect::<Vec<_>>()})
    }
}

/// 📊️ Adds the images of a partition up: the honest free bytes of the images on one host volume are their free bytes capped once by that volume's free bytes.
pub fn aggregate(rows: &[Measure]) -> Aggregate {
    let mut volumes: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for row in rows {
        let inside = (row.capacity_bytes - row.used_bytes).max(0);
        let before = volumes.get(row.volume.as_str()).copied().unwrap_or((0, UNBOUNDED));
        volumes.insert(&row.volume, (before.0 + inside, before.1.min(row.host_free_bytes)));
    }
    Aggregate {
        shards: rows.len(),
        capacity_bytes: rows.iter().map(|row| row.capacity_bytes).sum(),
        used_bytes: rows.iter().map(|row| row.used_bytes).sum(),
        allocated_bytes: rows.iter().map(|row| row.allocated_bytes).sum(),
        slack_bytes: rows.iter().map(|row| (row.allocated_bytes - row.used_bytes).max(0)).sum(),
        free_bytes: volumes.values().map(|(free, host)| (*free).min(*host)).sum(),
        host_free_bytes: volumes.values().map(|(_, host)| *host).sum(),
        rows: rows.iter().map(|row| (row.id.clone(), (row.capacity_bytes - row.used_bytes).max(0).min(volumes[row.volume.as_str()].1))).collect(),
    }
}

/// 📏️ The volume facts the cache collector decides on for a sharded partition: the budget is the volume, the free bytes are what the budget leaves, never more than the honest free bytes of the aggregate.
pub fn volume_facts(capacity_bytes: i64, used_bytes: i64, free_bytes: i64, budget_bytes: i64) -> (i64, i64) {
    let volume = 1.max(if budget_bytes > 1 { capacity_bytes.min(budget_bytes) } else { capacity_bytes });
    (volume, 0.max(free_bytes.min(volume - used_bytes)))
}

/// 🚦️ One image's share of an upfront plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Need { pub id: String, pub volume: String, pub need_bytes: i64, pub slack_bytes: i64, pub host_free_bytes: i64, pub new_shard: bool }

/// 🚦️ What one host volume needs of an upfront plan.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeNeed { pub need_bytes: i64, pub host_free_bytes: i64, pub shortfall_bytes: i64 }

/// 🚦️ The upfront admission over all images: per host volume the expected growth plus the reserve against the volume's free bytes; the shortfall adds up over volumes.
pub fn admission(rows: &[Need], reserve_bytes: i64, slack_credit_basis_points: i64) -> (Vec<(String, VolumeNeed)>, i64) {
    let mut volumes: Vec<(String, (i64, i64))> = Vec::new();
    for row in rows {
        let growth = (row.need_bytes - row.slack_bytes * slack_credit_basis_points / 10000).max(0) + if row.new_shard { number(protocol(), "birthAllocationBytes") } else { 0 };
        match volumes.iter_mut().find(|(volume, _)| *volume == row.volume) {
            Some((_, (need, host))) => { *need += growth; *host = (*host).min(row.host_free_bytes); }
            None => volumes.push((row.volume.clone(), (growth, row.host_free_bytes))),
        }
    }
    volumes.sort_by(|left, right| utf16_cmp(&left.0, &right.0));
    let mut shortfall = 0;
    let out = volumes.into_iter().map(|(volume, (need, host))| { let total = need + reserve_bytes; let short = (total - host).max(0); shortfall += short; (volume, VolumeNeed { need_bytes: total, host_free_bytes: host, shortfall_bytes: short }) }).collect();
    (out, shortfall)
}

/// 📌️ Resolves the program id the schema names (`disk-image-utility`) to its absolute path, the twin of `nativeImageProgramV1`; any other word is a path already.
fn resolved_program(id: &str) -> String { if id == "disk-image-utility" { "/usr/bin/hdiutil".to_owned() } else { id.to_owned() } }

/// 🔧️ The program and arguments of one lifecycle step (`create`, `attach`, `resize`; the detach is the guarded port `detach_layout`) of a platform with placeholders filled; `None` where the platform has no lifecycle.
pub fn lifecycle_command(platform: &str, step: &str, values: &[(&str, String)]) -> Option<(String, Vec<String>)> {
    let entry = &protocol()["lifecycle"][platform_key(platform)?];
    let (program, arguments) = (format!("{step}Program"), format!("{step}Arguments"));
    let fill = |text: &str| values.iter().fold(text.to_owned(), |text, (name, value)| text.replace(&format!("<{name}>"), value));
    Some((fill(&resolved_program(entry[&program].as_str()?)), entry[&arguments].as_array()?.iter().filter_map(Value::as_str).map(fill).collect()))
}

/// 🛡️ Detaches the image of `layout` through the one guarded detach port: the listing is re-read first and the image must still be the one mounted at the layout's mount point; politely only, a busy image is the caller's to wait for.
pub fn detach_layout(layout: &Layout, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    let request = image_detach::Request { image: &layout.image, mount: Some(&layout.mount_point), device: None, device_attached_by_caller: false, root: None, force: image_detach::Force::Never };
    let outcome = image_detach::detach(&image_detach::SystemPorts, &request, None, &image_detach::real_path, cancelled);
    if outcome.detached { Ok(()) } else { Err(image_detach::failure_text(&outcome, &[("image", &layout.image), ("mount", &layout.mount_point)])) }
}

/// 💬️ The bilingual line of a key that cannot get an image.
pub fn refused_text(key: &str, partition: &str, free: &str, need: &str) -> (String, String) { bilingual(&protocol()["messages"], "refused", &[("key", key.to_owned()), ("partition", partition.to_owned()), ("free", free.to_owned()), ("need", need.to_owned())]) }
/// 💬️ The bilingual line of a key whose image the machine budget refuses.
pub fn overcommitted_text(key: &str, partition: &str, committed: &str, budget: &str, need: &str) -> (String, String) { bilingual(&protocol()["messages"], "overcommitted", &[("key", key.to_owned()), ("partition", partition.to_owned()), ("committed", committed.to_owned()), ("budget", budget.to_owned()), ("need", need.to_owned())]) }
/// 💬️ The bilingual line of a partition whose shards failed in part.
pub fn partial_text(failed: &str, total: &str, partition: &str, ids: &str) -> (String, String) { bilingual(&protocol()["messages"], "partial", &[("failed", failed.to_owned()), ("total", total.to_owned()), ("partition", partition.to_owned()), ("ids", ids.to_owned())]) }

/// 🔭️ What a mounted image says about its space.
#[derive(Clone, Debug, PartialEq)]
pub struct Clamp { pub capacity_bytes: i64, pub used_bytes: i64, pub available_bytes: i64, pub inner_free_bytes: i64, pub phantom_bytes: i64, pub clamped: bool, pub starved: bool }

/// 🔭️ Reads the clamp of one mounted image from its capacity, the bytes it really holds and the bytes `statfs` reports as available.
pub fn clamp(capacity_bytes: i64, used_bytes: i64, available_bytes: i64) -> Clamp {
    let inner = (capacity_bytes - used_bytes).max(0);
    let phantom = (inner - available_bytes).max(0);
    let (slack, floor) = (number(relief(), "slackBytes"), number(relief(), "floorFreeBytes"));
    Clamp { capacity_bytes, used_bytes, available_bytes, inner_free_bytes: inner, phantom_bytes: phantom, clamped: phantom > slack, starved: available_bytes < floor && inner >= floor + slack }
}

/// 📐️ Whether an image is re-created smaller, and at which capacity.
pub fn right_size(capacity_bytes: i64, sized_bytes: i64, clamped: bool) -> (bool, i64) { (clamped && capacity_bytes - sized_bytes >= number(relief(), "alignBytes"), capacity_bytes.min(sized_bytes)) }

/// 📉️ What a clamped image is shrunk in place to, and whether it shrinks.
pub fn shrink(capacity_bytes: i64, used_bytes: i64, sized_bytes: i64, clamped: bool) -> (bool, i64) {
    let step = number(relief(), "alignBytes");
    let target = capacity_bytes.min(sized_bytes.max(align_up(used_bytes * 2, step)));
    (clamped && capacity_bytes - target >= step, target)
}

/// 🌡️ How much the host and the images need collecting now.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressure { pub level: &'static str, pub demand_bytes: i64, pub starved: Vec<String> }

/// 🌡️ `critical` below the critical host watermark, `hard` below the hard watermark or with a starved image, `soft` below the soft watermark, else `none`.
pub fn pressure(host_free_bytes: i64, images: &[(String, i64, i64, i64)]) -> Pressure {
    let starved: Vec<String> = images.iter().filter(|(_, capacity, used, available)| clamp(*capacity, *used, *available).starved).map(|(id, ..)| id.clone()).collect();
    let r = relief();
    let level = if host_free_bytes < number(r, "criticalHostFreeBytes") { "critical" } else if host_free_bytes < number(r, "hardHostFreeBytes") || !starved.is_empty() { "hard" } else if host_free_bytes < number(r, "softHostFreeBytes") { "soft" } else { "none" };
    Pressure { level, demand_bytes: if level == "none" { 0 } else { (number(r, "softHostFreeBytes") - host_free_bytes).max(0) }, starved }
}

/// ⏳️ How long a writer waits before its attempt: the last backoff step holds for every later attempt.
pub fn backoff_milliseconds(attempt: i64) -> i64 {
    let steps = relief()["backoffMilliseconds"].as_array().expect("backoff");
    steps[(attempt.max(1) as usize).min(steps.len()) - 1].as_i64().unwrap_or(0)
}

/// 🧮️ The text of bytes in GiB with one decimal, rounded half up as `toFixed(1)` of JavaScript does.
pub fn gib(bytes: i64) -> String {
    let tenths = (bytes * 10 + (1 << 29)).div_euclid(1 << 30);
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}

/// 🧾️ What a writer that met a full image reports.
#[derive(Clone, Debug, PartialEq)]
pub struct FullFacts { pub image: String, pub partition: String, pub capacity_bytes: i64, pub available_bytes: i64, pub inner_free_bytes: i64, pub host_free_bytes: i64, pub reclaimed_bytes: i64, pub attempts: i64 }

/// 💬️ The refusal of a full image in both languages.
pub fn full_text(facts: &FullFacts) -> (String, String) {
    bilingual(&relief()["messages"], "full", &[("image", facts.image.clone()), ("available", gib(facts.available_bytes)), ("capacity", gib(facts.capacity_bytes)), ("inner", gib(facts.inner_free_bytes)), ("host", gib(facts.host_free_bytes)), ("reclaimed", gib(facts.reclaimed_bytes)), ("attempts", facts.attempts.to_string()), ("command", relief()["command"].as_str().unwrap_or("").to_owned())])
}

/// 💬️ The line of a writer that relieves a full image and writes again.
pub fn retrying_text(image: &str, available_bytes: i64, reclaimed_bytes: i64, attempt: i64) -> (String, String) {
    bilingual(&relief()["messages"], "retrying", &[("image", image.to_owned()), ("available", gib(available_bytes)), ("reclaimed", gib(reclaimed_bytes)), ("attempt", attempt.to_string()), ("attempts", number(relief(), "attempts").to_string())])
}

/// 🛑️ A cancellation honoured between two attempts.
#[derive(Clone, Debug, PartialEq)]
pub struct Cancelled(pub String);

impl fmt::Display for Cancelled { fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { formatter.write_str(&self.0) } }

/// 🧾️ What a writer knows of its image when it relieves it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ImageFacts { pub partition: String, pub capacity_bytes: i64, pub available_bytes: i64, pub inner_free_bytes: i64, pub host_free_bytes: i64 }

/// 🔌️ What a writer needs from outside to relieve a full image.
pub trait ReliefPorts<E> {
    /// 🏷️ The image the writer writes to.
    fn image(&self) -> String;
    /// 🔭️ What the image says about its space now.
    fn facts(&mut self) -> Option<ImageFacts>;
    /// 🔓️ Releases the reserve file of the image; `true` when bytes were freed.
    fn release(&mut self) -> bool { false }
    /// ♻️ Reclaims for a demand and answers the bytes freed.
    fn reclaim(&mut self, demand_bytes: i64) -> Result<i64, String>;
    /// ⏳️ Waits.
    fn sleep(&mut self, milliseconds: i64);
    /// 💬️ Says one progress line.
    fn say(&mut self, _line: &(String, String)) {}
    /// 🛑️ Fails when the writer was cancelled.
    fn check(&mut self) -> Result<(), Cancelled> { Ok(()) }
    /// 🔎️ Whether the error is one the writer may retry.
    fn retryable(&self, _error: &E) -> bool { true }
    /// 💽️ Whether the error says that the disk is full.
    fn full(&self, error: &E) -> bool;
}

/// 🛑️ Why a relieved write ended.
#[derive(Debug)]
pub enum ReliefError<E> { Cancelled(Cancelled), Failed(E), Full { facts: FullFacts, cause: E } }

impl<E> ReliefError<E> {
    /// 💬️ The refusal of a full image as one line, or the cancellation.
    pub fn message(&self) -> Option<String> { match self { ReliefError::Cancelled(cancelled) => Some(cancelled.to_string()), ReliefError::Full { facts, .. } => Some(joined(&full_text(facts))), ReliefError::Failed(_) => None } }
}

/// 🆘️ Runs a write and, when it meets a full image, relieves the image and writes again instead of failing the task: the reserve file is released, the image reclaimed for the demand and the writer waits for the host, at most `attempts` times; other errors pass through; a write that stays refused ends in `ReliefError::Full` with the facts of the image.
pub fn retry_on_image_full<T, E, P: ReliefPorts<E>>(mut write: impl FnMut() -> Result<T, E>, ports: &mut P) -> Result<T, ReliefError<E>> {
    let r = relief();
    let mut reclaimed = 0;
    let mut failure = match write() { Ok(value) => return Ok(value), Err(error) => { if !ports.full(&error) || !ports.retryable(&error) { return Err(ReliefError::Failed(error)); } error } };
    for attempt in 1..=number(r, "attempts") {
        ports.check().map_err(ReliefError::Cancelled)?;
        let facts = ports.facts();
        let released = ports.release();
        let demand = (number(r, "softHostFreeBytes") - facts.as_ref().map_or(0, |row| row.host_free_bytes)).max(0);
        reclaimed += ports.reclaim(if released { 0 } else { demand.max(number(r, "floorFreeBytes")) }).unwrap_or(0);
        ports.say(&retrying_text(&ports.image(), facts.as_ref().map_or(0, |row| row.available_bytes), reclaimed, attempt));
        ports.sleep(backoff_milliseconds(attempt));
        ports.check().map_err(ReliefError::Cancelled)?;
        match write() { Ok(value) => return Ok(value), Err(error) => { if !ports.full(&error) || !ports.retryable(&error) { return Err(ReliefError::Failed(error)); } failure = error; } }
    }
    let facts = ports.facts().unwrap_or_default();
    Err(ReliefError::Full { facts: FullFacts { image: ports.image(), partition: facts.partition, capacity_bytes: facts.capacity_bytes, available_bytes: facts.available_bytes, inner_free_bytes: facts.inner_free_bytes, host_free_bytes: facts.host_free_bytes, reclaimed_bytes: reclaimed, attempts: number(r, "attempts") }, cause: failure })
}

/// 🚧️ The host free bytes below which no lane birth or image growth starts.
pub fn critical_host_free_bytes() -> u64 { number(relief(), "criticalHostFreeBytes").max(0) as u64 }

/// 🛑️ The host volume is below its critical watermark and stays there after one collection.
#[derive(Clone, Debug, PartialEq)]
pub struct HostCritical { pub partition: String, pub free_bytes: i64 }

impl HostCritical {
    /// 💬️ The refusal in both languages.
    pub fn text(&self) -> (String, String) {
        bilingual(&relief()["messages"], "critical", &[("partition", self.partition.clone()), ("free", gib(self.free_bytes)), ("critical", gib(number(relief(), "criticalHostFreeBytes"))), ("command", relief()["command"].as_str().unwrap_or("").to_owned())])
    }
}

impl fmt::Display for HostCritical { fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { formatter.write_str(&joined(&self.text())) } }

/// 🔌️ What the critical-watermark guard touches.
pub trait CriticalPorts {
    /// 💽️ The free bytes of the host volume now.
    fn host_free(&mut self) -> i64;
    /// ♻️ One bounded, cancellable collection.
    fn collect(&mut self) -> Result<(), String>;
}

/// 🚧️ Lets a lane birth or an image growth start only while the host volume has its critical free bytes: below them it collects once and measures again, then refuses. Answers the free bytes it saw.
pub fn require_host_above_critical<P: CriticalPorts>(partition: &str, ports: &mut P) -> Result<i64, HostCritical> {
    let critical = number(relief(), "criticalHostFreeBytes");
    let free = ports.host_free();
    if free >= critical { return Ok(free); }
    let _ = ports.collect();
    let free = ports.host_free();
    if free < critical { Err(HostCritical { partition: partition.to_owned(), free_bytes: free }) } else { Ok(free) }
}

/// 📸️ What the source-snapshot recovery of a launcher touches: the unit-cache collection after the out-of-space, the cancellation, the host free bytes, the partition behind the cache root, the quiet time the cache ledger declares for snapshots and the prune of the backing.
pub trait SnapshotWorld {
    /// ♻️ Collects after the out-of-space and says so.
    fn collect_after_out_of_space(&mut self) -> Result<(), String>;
    /// 🛑️ Fails when the control was cancelled.
    fn check(&mut self) -> Result<(), String>;
    /// 💽️ The free bytes of the host volume now.
    fn host_free(&mut self) -> i64;
    /// 🧭️ The partition directory behind the cache root.
    fn partition(&mut self) -> Option<PathBuf>;
    /// ⏳️ The quiet milliseconds of the `source-snapshots` area of the cache ledger.
    fn quiet_milliseconds(&mut self) -> Option<u64>;
    /// 🗑️ Prunes the snapshots held by the backing until the target is available.
    fn prune(&mut self, backing: &Path, target_available_bytes: i64, quiet_milliseconds: u64) -> Result<(), String>;
}

/// 📸️ The source-snapshot recovery (`cargo:source-snapshot-recovery`) wrapped as the critical-watermark guard: one collection that prunes the snapshots held by the backing of the cache root when the host stays below the critical watermark.
pub struct SnapshotRecovery<W: SnapshotWorld>(pub W);

impl<W: SnapshotWorld> CriticalPorts for SnapshotRecovery<W> {
    fn host_free(&mut self) -> i64 { self.0.host_free() }
    fn collect(&mut self) -> Result<(), String> {
        let target = number(relief(), "criticalHostFreeBytes");
        self.0.collect_after_out_of_space()?;
        self.0.check()?;
        if self.0.host_free() >= target { return Ok(()); }
        let Some(backing) = self.0.partition() else { return Ok(()) };
        let Some(quiet) = self.0.quiet_milliseconds() else { return Ok(()) };
        self.0.prune(&backing, target, quiet)
    }
}

/// 🔄️ What a command that may run out of space answers.
pub trait Execution { /// 🈵️ Whether the command found its image full.
    fn full(&self) -> bool; }

/// 🔄️ Runs a command; while it reports a full image and retries remain, hands the failed run to `collect` and runs again. A `collect` that answers `Err` ends the retries and that run is the answer (the volumes are still short); otherwise the command returned is the last one run; `still_full` is called when a retry failed the same way.
pub fn retry_when_full<E: Execution>(mut run: impl FnMut() -> E, mut collect: impl FnMut(E) -> Result<(), E>, mut still_full: impl FnMut(), retries: Option<i64>) -> E {
    let retries = retries.unwrap_or_else(|| number(recovery(), "outOfSpaceRetries"));
    let mut execution = run();
    let mut attempt = 0;
    while execution.full() && attempt < retries {
        if let Err(held) = collect(execution) { return held; }
        execution = run();
        if execution.full() { still_full(); }
        attempt += 1;
    }
    execution
}

/// 🪴️ Whether a full reusable Cargo lane can be retired and retried after proven growth.
pub fn lane_growth_decision(full: bool, shared: bool, fresh: bool, lane: bool, verdict: &str, remaining: bool) -> bool { full && shared && !fresh && lane && verdict == recovery()["growsVerdict"].as_str().unwrap_or("grows") && remaining }

/// 🪴️ The typed retryable full-image signal of a lane that must grow after its retirement.
#[derive(Clone, Debug, PartialEq)]
pub struct LaneGrowthRequired;

impl LaneGrowthRequired {
    /// 🏷️ The error code of the signal, the one of a full disk.
    pub const CODE: &'static str = "ENOSPC";
}

impl fmt::Display for LaneGrowthRequired { fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { formatter.write_str("Cargo lane requires growth after retirement") } }

/// 🪴️ Raises the retryable full-image signal only for a proven growable reusable lane.
pub fn require_lane_growth(full: bool, shared: bool, fresh: bool, lane: bool, verdict: &str, remaining: bool) -> Result<(), LaneGrowthRequired> { if lane_growth_decision(full, shared, fresh, lane, verdict, remaining) { Err(LaneGrowthRequired) } else { Ok(()) } }

/// 🔁️ Retries a full Cargo lane only while the existing image recovery budget permits it: `retry` wraps the run (it repeats it after a collection) and the run learns whether a growth retry remains.
pub fn retry_lane_growth<T>(attempts: i64, retry: impl FnOnce(&mut dyn FnMut() -> T) -> T, mut run: impl FnMut(bool) -> T) -> T {
    let mut count = 0;
    retry(&mut || { let remaining = count < attempts; count += 1; run(remaining) })
}

/// 🈵️ What a full lane image does next.
#[derive(Clone, Debug, PartialEq)]
pub enum LaneVerdict { Grows { target_bytes: i64 }, Capped { reason: &'static str } }

/// 🈵️ What decides the outlook of a full lane image.
pub struct FullLane<'a> { pub platform: &'a str, pub rule: &'a Value, pub capacity_bytes: i64, pub used_bytes: i64, pub peak_bytes: i64, pub host_free_bytes: i64, pub host_keep_bytes: Option<i64>, pub budget_room_bytes: Option<i64> }

/// 🈵️ Decides the outlook of a full lane image from the growth plan over the lane's peak: the image `grows` when no build holds it, or stays `capped` for the reason the plan names.
pub fn lane_full_verdict(input: &FullLane) -> Result<LaneVerdict, String> {
    let rule = Json::parse(&input.rule.to_string()).ok_or_else(|| "Closed image shard rule required".to_owned())?;
    let facts = growth::Facts { capacity_bytes: input.capacity_bytes, used_bytes: input.used_bytes, measured_bytes: Some(input.peak_bytes.max(input.used_bytes)), host_free_bytes: input.host_free_bytes, host_keep_bytes: input.host_keep_bytes, budget_room_bytes: input.budget_room_bytes, held: false };
    let plan = growth::plan(input.platform, &rule, &facts);
    Ok(if plan.action == "grow" || plan.action == "wait" { LaneVerdict::Grows { target_bytes: plan.target_bytes } } else { LaneVerdict::Capped { reason: plan.reason } })
}

/// 🌫️ The dependency byte that changed under a pass: the path, what was expected and what was observed.
#[derive(Clone, Debug, PartialEq)]
pub struct Drift { pub path: String, pub expected: String, pub observed: String }

/// 🔁️ Whether a drift may still be recovered.
pub type MayRetry = Rc<dyn Fn(&Drift) -> bool>;

/// 🔁️ Retries a retired Cargo pass only after a new dependency-byte witness and a successful graph admission: `compile` runs the pass for a retry suffix (and learns whether a drift may still retire it), `diagnose` finds the drift of an outcome, `admit` admits the graph of the retry.
pub fn run_pass_attempts<T, E>(mut compile: impl FnMut(&str, Option<MayRetry>) -> T, mut diagnose: impl FnMut(&T) -> Option<Drift>, mut admit: impl FnMut(&Drift, &str) -> Result<(), E>) -> Result<T, E> {
    let suffixes: Vec<String> = recovery()["retrySuffixes"].as_array().map(|rows| rows.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
    let recovered: Rc<std::cell::RefCell<std::collections::BTreeSet<String>>> = Rc::default();
    let witness = |drift: &Drift| serde_json::to_string(&[&drift.path, &drift.expected, &drift.observed]).unwrap_or_default();
    let may_retry: MayRetry = { let recovered = recovered.clone(); Rc::new(move |drift: &Drift| !recovered.borrow().contains(&serde_json::to_string(&[&drift.path, &drift.expected, &drift.observed]).unwrap_or_default())) };
    let mut outcome = compile("", if suffixes.is_empty() { None } else { Some(may_retry.clone()) });
    for (index, suffix) in suffixes.iter().enumerate() {
        let Some(drift) = diagnose(&outcome) else { break };
        if !may_retry(&drift) { break; }
        recovered.borrow_mut().insert(witness(&drift));
        admit(&drift, suffix)?;
        outcome = compile(suffix, if index + 1 < suffixes.len() { Some(may_retry.clone()) } else { None });
    }
    Ok(outcome)
}

/// 💽️ Whether a text says that the disk is full: POSIX and Windows error names or native runtime and database diagnostic text.
pub fn disk_full_text(text: &str) -> bool {
    let lower = text.to_lowercase();
    ["enospc", "edquot", "no space left on device", "database or disk is full", "sqlite_full", "disk quota exceeded", "not enough space on the disk", "nicht genügend speicherplatz auf dem datenträger"].iter().any(|needle| lower.contains(needle))
        || lower.match_indices("the disk is full").any(|(at, found)| !lower[..at].chars().next_back().is_some_and(word) && !lower[at + found.len()..].chars().next().is_some_and(word))
}

fn word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// 💽️ Whether an I/O error says that the disk is full: the error code of the host or its text.
pub fn io_disk_full(error: &std::io::Error) -> bool {
    error.raw_os_error().is_some_and(|code| if cfg!(windows) { matches!(code, 112 | 39) } else if cfg!(target_os = "macos") { matches!(code, 28 | 69) } else { matches!(code, 28 | 122) }) || disk_full_text(&error.to_string())
}

#[path = "🌱️lane-growth/🦀️.rs"]
pub mod lane_growth;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
