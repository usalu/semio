//! 📐️ The pure sizing laws of the elastic and host-shared cache images: platform cap, growth ceiling, grown size and host share; the policy numbers come from the budget policy.
//! @see ./🟦️.ts

use semio_framework_io_ordered_json::Json;

fn number(rule: &Json, key: &str) -> f64 { rule.get(key).and_then(Json::as_f64).unwrap_or(0.0) }

/// 🧱️ The most bytes one image may be born or grown with on a platform (`darwin`, `linux`, `win32`): macOS unmaps APFS containers only up to 2^35 bytes. `None` for a platform without a limit.
pub fn image_cap_bytes(platform: &str) -> Option<f64> {
    Some(match platform { "darwin" => 34359738368.0, "linux" => 137438953472.0, "win32" | "windows" => 68719476736.0, _ => return None })
}

/// 🏔️ The largest size an existing image may grow to: the host free bytes plus the image's own host allocation, less the larger of the absolute floor and the percent floor of that sum, never above the rule maximum or the platform cap.
pub fn growth_ceiling(rule: &Json, platform: &str, host_free: f64, allocated: f64) -> f64 {
    let total = host_free + allocated;
    let kept = number(rule, "growHostFreeFloorBytes").max((total * number(rule, "growHostFreeFloorPercent") / 100.0).floor());
    number(rule, "maximumBytes").min(image_cap_bytes(platform).unwrap_or(f64::INFINITY)).min((total - kept).max(0.0))
}

/// 📈️ The size a pressed image grows to: half again its capacity (at least the next alignment step), never above the growth ceiling; a capacity that cannot grow answers itself.
pub fn growth(rule: &Json, platform: &str, capacity: f64, host_free: f64, allocated: f64) -> f64 {
    let align = number(rule, "alignBytes").max(1.0);
    let wanted = (capacity * 3.0 / 2.0 / align).ceil() * align;
    let target = (wanted.min(growth_ceiling(rule, platform, host_free, allocated)) / align).floor() * align;
    capacity.max(target)
}

/// 🎯️ The filesystem bytes a pressed elastic image grows to (its envelope grown, less the envelope unit), `None` for an image that is not elastic, not automatic or not pressed.
pub fn grow_target(rule: Option<&Json>, platform: &str, filesystem_bytes: f64, free_bytes: Option<f64>, host_free: f64, allocated: f64, unit: f64) -> Option<f64> {
    let rule = rule.filter(|rule| rule.get("automatic").and_then(Json::as_bool) == Some(true))?;
    let free = free_bytes?;
    if free >= number(rule, "pressureFreeBytes") { return None; }
    let grown = growth(rule, platform, filesystem_bytes + unit, host_free, allocated) - unit;
    (grown > filesystem_bytes).then_some(grown)
}

/// 📏️ The capacity a new fixed image gets: its declared capacity cut down to the share of the host free bytes (aligned down to whole MiB) but never below the declared need (aligned up to whole MiB), never below 64 MiB or the declaration when that is smaller.
pub fn host_share_capacity(declared: f64, host_share_percent: f64, host_free: f64, need: f64) -> f64 {
    const MIB: f64 = 1048576.0;
    let share = (host_free * host_share_percent / 100.0 / MIB).floor() * MIB;
    let need = (need / MIB).ceil() * MIB;
    declared.min(67108864.0).max(declared.min(share.max(need)))
}

/// 🌗️ The plan of a cache image on a host: the declared capacity cut down to the share of the free bytes above the host floor (aligned down to whole MiB), or degraded (`false`) when that share is below the minimum; a degraded plan names the minimum, never above the declaration. The twin of `hostSharePlanV1`.
pub fn host_share_plan(declared: f64, percent: f64, host_free: f64, host_floor: f64, minimum: f64) -> (bool, f64) {
    const MIB: f64 = 1048576.0;
    let share = ((host_free - host_floor).max(0.0) * percent / 100.0 / MIB).floor() * MIB;
    let minimum = (minimum / MIB).ceil() * MIB;
    if share < minimum { (false, declared.min(minimum)) } else { (true, declared.min(share)) }
}

/// 🪶️ The capacity a new image is born with on a host that holds only `host_free` bytes: the free bytes less the initial extent of the creation (aligned down to whole MiB), never below 64 MiB or the capacity when that is smaller. `hdiutil resize` refuses any size beyond the free bytes of the host volume although the backing stays sparse.
pub fn host_fit_capacity(capacity: f64, host_free: f64, initial: f64) -> f64 {
    const MIB: f64 = 1048576.0;
    let room = ((host_free - initial).max(0.0) / MIB).floor() * MIB;
    capacity.min(67108864.0).max(capacity.min(room))
}

/// 🔔️ The free bytes of the mounted image below which an automatic elastic partition counts as pressed, by partition id.
pub fn pressure(policy: &Json, id: &str) -> Option<f64> {
    let rule = policy.get("elastic")?.get(id)?;
    (rule.get("automatic").and_then(Json::as_bool) == Some(true)).then(|| number(rule, "pressureFreeBytes"))
}
