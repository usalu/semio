//! 🖥️ The host facts of a mounted image: the filesystem figures of `df` and, on macOS, what `diskutil` knows beyond them (the bytes the volume really uses, the free bytes of its APFS container). Every system command runs under a bounded deadline, so a wedged `diskarbitrationd` can slow a measurement down by that deadline and no more.
//! @see ../🧬️schema/🔣️.json
//! @see https://ss64.com/mac/diskutil.html

use super::{kick, policy};
use serde_json::Value;

fn text(name: &str) -> String { policy()["host"][name].as_str().expect("host policy text").to_owned() }
fn number(name: &str) -> u64 { policy()["host"][name].as_u64().expect("host policy number") }
fn words(name: &str) -> Vec<String> { policy()["host"][name].as_array().expect("host policy list").iter().map(|word| word.as_str().expect("word").to_owned()).collect() }

/// 📏️ The figures of one filesystem as `df -k -P` states them: its size and the bytes available to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Df { pub capacity_bytes: u64, pub available_bytes: u64 }

/// 🔎️ Reads the one data row of `df -k -P <path>` (POSIX format: filesystem, 1024-blocks, used, available, capacity, mount point; the filesystem name may hold spaces).
pub fn parse_df(output: &str) -> Option<Df> {
    let row = output.lines().skip(1).find(|line| !line.trim().is_empty())?;
    let fields: Vec<&str> = row.split_whitespace().collect();
    if fields.len() < 6 { return None; }
    let tail = &fields[fields.len() - 5..];
    let (blocks, available) = (tail[0].parse::<u64>().ok()?, tail[2].parse::<u64>().ok()?);
    Some(Df { capacity_bytes: blocks.checked_mul(1024)?, available_bytes: available.checked_mul(1024)? })
}

fn integer(info: &Value, key: &str) -> Option<u64> { info.get(key).and_then(Value::as_u64) }

/// 🧮️ The bytes the volume really uses, from `diskutil info -plist`: only when the document describes this very mount point as the filesystem the policy names and the figure lies inside the capacity.
pub fn used_bytes(info: &Value, mount: &str, real_mount: &str, capacity_bytes: u64) -> Option<u64> {
    let listed = info.get(policy()["host"]["mountPointKey"].as_str()?)?.as_str()?;
    let kind = info.get(policy()["host"]["filesystemTypeKey"].as_str()?)?.as_str()?;
    let used = integer(info, policy()["host"]["volumeUsedKey"].as_str()?)?;
    (capacity_bytes > 0 && (listed == mount || listed == real_mount) && kind == policy()["host"]["darwinFilesystemType"].as_str()? && used > 0 && used <= capacity_bytes).then_some(used)
}

/// 🧮️ The free bytes of the APFS container behind a volume, from `diskutil info -plist`.
pub fn container_free_bytes(info: &Value) -> Option<u64> { integer(info, policy()["host"]["containerFreeKey"].as_str()?) }

/// 🪟️ What is known of one mounted image right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts { pub capacity_bytes: u64, pub available_bytes: u64, pub used_bytes: u64, pub container_free_bytes: Option<u64> }

/// 🪟️ Measures a mount point: capacity and available bytes from `df`, and on macOS the really used bytes and the container free bytes from `diskutil`; a `diskutil` that fails or does not end inside its deadline leaves the `df` figures (used = capacity - available) and no container figure. `None` when `df` itself does not answer.
pub fn measure(run: &dyn Fn(&str, &[String]) -> Result<String, String>, mount: &str, real_mount: &str, darwin: bool) -> Option<Facts> {
    let mut arguments = words("dfArguments");
    arguments.push(mount.to_owned());
    let df = parse_df(&run(&text("dfProgram"), &arguments).ok()?)?;
    let fallback = df.capacity_bytes.saturating_sub(df.available_bytes);
    let info = darwin.then(|| { let mut arguments = words("infoArguments"); arguments.push(mount.to_owned()); run(&text("infoProgram"), &arguments).ok().map(|output| kick::plist(&output)) }).flatten();
    Some(Facts {
        capacity_bytes: df.capacity_bytes,
        available_bytes: df.available_bytes,
        used_bytes: info.as_ref().and_then(|info| used_bytes(info, mount, real_mount, df.capacity_bytes)).unwrap_or(fallback),
        container_free_bytes: info.as_ref().and_then(container_free_bytes),
    })
}

/// 🏃️ The runner of this module: a clean environment and the policy deadline, nothing else.
pub fn bounded<'a>(cancelled: &'a dyn Fn() -> bool) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a { kick::bounded_runner(number("deadlineMilliseconds"), cancelled) }
