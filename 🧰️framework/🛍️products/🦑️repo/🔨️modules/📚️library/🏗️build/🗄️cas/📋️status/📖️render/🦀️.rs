//! 📖️ Projects CAS observations into the public JSON or bilingual text.

use super::{DEFINITIONS, Limits, POLICY, Partition, Request, Usage, census_usage, keep_free, limits, reserve, reserve_floor, role, safe_integer, usage_hint};
use serde_json::{json, Value};

fn gib(bytes: f64) -> String { ((bytes / 1_073_741_824. * 100. + 0.5).floor() / 100.).to_string() }
fn percent(fraction: f64) -> String { ((fraction * 1000. + 0.5).floor() / 10.).to_string() }
fn age(now: u64, was: i64, divisor: f64) -> String { ((now as f64 - was as f64) / divisor + 0.5).floor().max(0.).to_string() }
fn used_fraction(partition: &Partition) -> f64 { (partition.total_bytes - partition.free_bytes) as f64 / partition.total_bytes as f64 }

fn text(language: &str, key: &str, values: &[(&str, String)]) -> String {
    let source = DEFINITIONS["Messages"]["const"][key][language].as_str().expect("authored CAS message");
    let mut parts = source.split('{');
    let mut result = String::from(parts.next().unwrap_or_default());
    for part in parts {
        let (key, tail) = part.split_once('}').expect("authored CAS message field");
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) { result.push_str(value); }
        result.push_str(tail);
    }
    result
}

fn bytes(row: &Value) -> Option<i64> { safe_integer(&row["bytes"]) }
fn count(row: &Value) -> Option<i64> {
    row["objects"].is_null().then_some(0).or_else(|| safe_integer(&row["objects"]))
}

struct Summary<'a> {
    census: Option<(&'a Value, Usage)>,
    hint: Option<Usage>,
    holders: Vec<Value>,
    referenced: i64,
    unreferenced: i64,
    objects: i64,
    bytes: i64,
    leased: i64,
    expired: i64,
}

impl<'a> Summary<'a> {
    fn new(census: &'a Value, hint: &Value) -> Option<Self> {
        let hint = usage_hint(hint);
        let mut summary = Self { census:census_usage(census).map(|row| (census,row)), hint, holders:Vec::new(), referenced:0,
            unreferenced:0, objects:0, bytes:hint.map_or(0, |row| row.bytes), leased:0, expired:0 };
        if let Some((census, usage)) = summary.census {
            let classes = &census["classes"];
            if classes.as_object()?.values().any(|row| bytes(row).is_none()) { return None; }
            summary.bytes = usage.bytes;
            summary.objects = count(census)?;
            summary.leased = count(&classes["leased"])?;
            summary.expired = count(&classes["expired"])?;
            summary.referenced = bytes(&classes["pinned"])? + bytes(&classes["held"])? + bytes(&classes["leased"])?;
            summary.unreferenced = bytes(&classes["expired"])? + bytes(&classes["unreferenced"])?;
            for row in census["holders"].as_array()? {
                summary.holders.push(json!({"kind":row["kind"].as_str()?,"holder":row["holder"].as_str()?,"label":row["label"].as_str()?,
                    "entries":safe_integer(&row["entries"])?,"digests":safe_integer(&row["objects"])?,"bytes":bytes(row)?}));
            }
            summary.holders.push(json!({"kind":"inputs","holder":"transient-inputs","label":"transient-inputs","entries":0,
                "digests":safe_integer(&classes["leased"]["objects"])?,"bytes":bytes(&classes["leased"])?}));
        }
        Some(summary)
    }

    fn newest(&self) -> Option<Usage> {
        match (self.census.map(|(_, usage)| usage), self.hint) {
            (Some(census), Some(hint)) if hint.at_ms >= census.at_ms => Some(hint),
            (census, hint) => census.or(hint),
        }
    }

    fn census_lines(&self, language: &str, now: u64) -> (String, Vec<String>) {
        let Some((census, usage)) = self.census else { return (text(language, "statusNoCensus", &[]), Vec::new()); };
        let mut fields = vec![("age", age(now, usage.at_ms, 1000.))];
        fields.extend(census["classes"].as_object().expect("checked census classes").iter()
            .map(|(key, row)| (key.as_str(), gib(bytes(row).expect("checked byte count") as f64))));
        let mut lines = vec![text(language, "statusHolders", &[
            ("holders", self.holders.len().to_string()), ("referenced", gib(self.referenced as f64)),
            ("unreferenced", gib(self.unreferenced as f64)),
        ])];
        for row in &self.holders {
            lines.push(text(language, "statusHolder", &[
                ("kind", row["kind"].as_str().expect("checked holder").into()),
                ("label", row["label"].as_str().expect("checked label").into()),
                ("entries", row["entries"].to_string()), ("digests", row["digests"].to_string()),
                ("gib", gib(bytes(row).expect("checked holder bytes") as f64)),
            ]));
        }
        (text(language, "statusCensus", &fields), lines)
    }

    fn collection_line(&self, language: &str, now: u64) -> String {
        self.hint.map_or_else(|| text(language, "statusNoCollection", &[]), |hint|
            text(language, "statusCollection", &[("age",age(now,hint.at_ms,60_000.)),("gib",gib(hint.bytes as f64))]))
    }
}

fn held_line(language: &str, blocked: &Value) -> String {
    let bytes = |value: &Value| gib(value.as_f64().unwrap_or_default());
    let minutes = (POLICY.slice_backoff_max_ms as f64 / 60_000.).round().to_string();
    let mut values = vec![("usedGib",bytes(&blocked["usedBytes"])),("aimGib",bytes(&blocked["aimBytes"])),("passes",blocked["passes"].to_string()),("maxMinutes",minutes)];
    let holders = &blocked["holders"];
    if !holders.is_object() { return text(language,"sliceHeldUnknown",&values); }
    values.extend([("serverGib","server"),("pinsGib","pins"),("heldGib","held"),("leasedGib","leased"),("linkedGib","linked"),("youngGib","young")].map(|(name,key)| (name,bytes(&holders[key]))));
    text(language,"sliceHeld",&values)
}

fn fraction(value: f64) -> Value {
    if value == 0. || value == 1. { json!(value as u64) } else { json!(value) }
}

pub(super) fn output(request: &Request, root: &str, partition: Option<&Partition>, census: &Value, hint: &Value, blocked: &Value, now: u64) -> Option<String> {
    let policy = &*POLICY;
    let summary = Summary::new(census,hint)?;
    if partition.is_some_and(|p| p.total_bytes == 0 || p.free_bytes > p.total_bytes || p.role.as_deref().is_some_and(|id| role(Some(id)).id != id)) {
        return None;
    }
    let role = role(partition.and_then(|partition| partition.role.as_deref()));
    let Limits { budget, refusal, effective, held, partition: watermarks } = limits(partition, summary.newest(), role);
    let kept = partition.map_or(0, |partition| keep_free(role, partition.total_bytes));
    let reserved = partition.map(|partition| reserve(role, partition.total_bytes));
    let distance = partition.zip(reserved).map(|(partition, reserve)| partition.free_bytes as i128 - reserve as i128);
    if request.json {
        let mut result = json!({"version":1,"root":root,"role":role.id});
        if let Some((reserve, distance)) = reserved.zip(distance) {
            result["reserveBytes"] = json!(reserve);
            result["reserveDistanceBytes"] = json!(i64::try_from(distance).ok()?);
        }
        if kept > 0 {
            result["keepFreeBytes"] = json!(kept);
            result["refusalCapBytes"] = json!(refusal);
        }
        let fields = json!({
            "capBytes":policy.cap_bytes,"budgetCapBytes":budget,"heldCapBytes":held,"effectiveCapBytes":effective,
            "highWatermarkBytes":(effective as f64 * policy.high_watermark).floor() as u64,
            "lowWatermarkBytes":(effective as f64 * policy.low_watermark).floor() as u64,
            "incrementBytes":policy.increment_bytes,"transientLeaseMs":policy.transient_lease_ms,"requesterLeaseMs":policy.requester_lease_ms,
            "transient":{"leased":summary.leased,"expired":summary.expired},
            "lastCollection":summary.hint.map(|hint| json!({"atMs":hint.at_ms,"bytes":hint.bytes})),
            "census":summary.census.map(|(census,_)| census),"holders":summary.holders,
            "referencedBytes":summary.referenced,"unreferencedBytes":summary.unreferenced,"objects":summary.objects,"bytes":summary.bytes
        });
        if blocked.is_object() { result["sliceHeld"] = blocked.clone(); }
        result.as_object_mut()?.extend(fields.as_object()?.iter().map(|(key,value)| (key.clone(),value.clone())));
        if let Some(partition) = partition {
            let mut observed = json!({"partition":partition.partition,"totalBytes":partition.total_bytes,"freeBytes":partition.free_bytes});
            if let Some(role) = &partition.role { observed["role"] = json!(role); }
            if let Some(total) = partition.host_total_bytes { observed["hostTotalBytes"] = json!(total); }
            observed["usedFraction"] = fraction(used_fraction(partition));
            result["partition"] = observed;
        }
        return serde_json::to_string_pretty(&result).ok();
    }
    let language = request.language.as_deref().unwrap_or("en");
    let (census, holders) = summary.census_lines(language,now);
    let mut lines = vec![
        text(language,"status",&[("root",root.into()),("objects",summary.objects.to_string()),
            ("usedGib",gib(summary.bytes as f64)),("capGib",gib(effective as f64)),("heldGib",gib(held as f64))]),
        census,
        text(language,"statusCap",&[("role",role.id.clone()),("effectiveGib",gib(effective as f64)),
            ("capGib",gib(budget as f64)),("heldGib",gib(held as f64)),
            ("highGib",gib(effective as f64*policy.high_watermark)),("lowGib",gib(effective as f64*policy.low_watermark)),
            ("incrementGib",gib(policy.increment_bytes as f64)),("transient",(summary.leased+summary.expired).to_string()),
            ("leaseMinutes",(policy.requester_lease_ms as f64/60_000.).round().to_string())]),
    ];
    if let Some(((partition, reserve),distance)) = partition.zip(reserved).zip(distance) {
        lines.push(text(language,if distance < 0 {"statusReserveBreached"} else {"statusReserve"},&[
            ("reserveGib",gib(reserve as f64)),("role",role.id.clone()),("percent",role.reserve_percent.to_string()),
            ("floorGib",gib(reserve_floor(role,partition.total_bytes) as f64)),("freeGib",gib(partition.free_bytes as f64)),
            ("distanceGib",gib(distance.abs() as f64)),
        ]));
    }
    if kept > 0 {
        lines.push(text(language,"statusKeepFree",&[("keepGib",gib(kept as f64)),("refusalGib",gib(refusal as f64))]));
    }
    lines.extend(holders);
    lines.push(summary.collection_line(language,now));
    if blocked.is_object() { lines.push(held_line(language,blocked)); }
    if let Some(partition) = partition {
        lines.push(text(language,"statusPartition",&[("partition",partition.partition.clone()),("usedPercent",percent(used_fraction(partition))),
            ("freeGib",gib(partition.free_bytes as f64)),("highPercent",percent(watermarks.high_used_fraction)),
            ("lowPercent",percent(watermarks.low_used_fraction)),("criticalPercent",percent(watermarks.critical_used_fraction))]));
    }
    Some(lines.join("\n"))
}
