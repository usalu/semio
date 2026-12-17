//! 🖥️ The host facts of a cache volume: the filesystem figures of `df`. Every system command runs under a bounded deadline, so a wedged system daemon can slow a measure but never block it.
//! @see ../🧬️schema/🔣️.json
//! @see https://pubs.opengroup.org/onlinepubs/9699919799/utilities/df.html

use super::policy;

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

/// 🪟️ What is known of one cache volume right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts { pub capacity_bytes: u64, pub available_bytes: u64, pub used_bytes: u64 }

/// 🪟️ Measures a mount point: capacity and available bytes from `df`, the used bytes as their difference; `None` when `df` fails or does not end inside its deadline.
pub fn measure(run: &dyn Fn(&str, &[String]) -> Result<String, String>, mount: &str) -> Option<Facts> {
    let mut arguments = words("dfArguments");
    arguments.push(mount.to_owned());
    let df = parse_df(&run(&text("dfProgram"), &arguments).ok()?)?;
    Some(Facts { capacity_bytes: df.capacity_bytes, available_bytes: df.available_bytes, used_bytes: df.capacity_bytes.saturating_sub(df.available_bytes) })
}

/// 🏃️ The runner of this module: a clean environment and the policy deadline, nothing else.
pub fn bounded<'a>(cancelled: &'a dyn Fn() -> bool) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a { bounded_runner(number("deadlineMilliseconds"), cancelled) }

/// 🏃️ A command runner with its own deadline in milliseconds: a clean environment, output captured; a command that does not end by then, or when cancelled, is killed and answers `Err`, so a wedged system daemon never blocks the caller beyond it.
pub fn bounded_runner<'a>(deadline_milliseconds: u64, cancelled: &'a dyn Fn() -> bool) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a {
    move |program, args| {
        use std::io::Read;
        use std::process::{Command, Stdio};
        let mut child = Command::new(program).args(args).env_clear().env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin").env("LANG", "C").env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error| format!("{program}: {error}"))?;
        let (mut out, mut err) = (child.stdout.take().expect("stdout"), child.stderr.take().expect("stderr"));
        let reader = std::thread::spawn(move || { let mut text = String::new(); let _ = out.read_to_string(&mut text); text });
        let errors = std::thread::spawn(move || { let mut text = String::new(); let _ = err.read_to_string(&mut text); text });
        let started = std::time::Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|error| error.to_string())? { break status; }
            if cancelled() || started.elapsed().as_millis() as u64 > deadline_milliseconds { let _ = child.kill(); let _ = child.wait(); return Err(format!("{program}: {}", if cancelled() { "cancelled" } else { "timed out" })); }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let (stdout, stderr) = (reader.join().unwrap_or_default(), errors.join().unwrap_or_default());
        if status.success() { Ok(stdout) } else { Err(format!("{program} {}: {}", args.join(" "), stderr.trim())) }
    }
}
