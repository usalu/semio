//! 🪜️ The build scheduling class (on Windows the owned launcher `configure_console` of the windows-child module starts every child below normal, the priority class the nice value 10 names) of every child the owned spawner starts: the nice value everywhere, and Background on macOS or idle input/output on Linux only when the class names them (the `batch` class of the build role names neither), all read from the one declaration in `🧬️schema/🔣️.json` that the TypeScript twin reads too.

#[cfg(unix)]
use std::process::Command;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 🎚️ The facts one build child is lowered by.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Plan {
    pub nice: i32,
    pub background: bool,
    pub idle_io: bool,
}

/// 📜️ The plan of the `build` role, read from the declared classes.
/// @see ./🧬️schema/🔣️.json
pub fn build_plan() -> Plan {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the priority schema is valid JSON");
    let definitions = &schema["definitions"];
    let class = &definitions["Classes"]["const"][definitions["Roles"]["const"]["build"].as_str().expect("the build role names a class")];
    Plan { nice: class["nice"].as_i64().expect("a class has a nice value") as i32, background: class["darwin"]["processType"] == "Background", idle_io: class["linux"]["ioSchedulingClass"] == "idle" }
}

/// 🪜️ Lowers the child of `command` before it executes: the nice value, Background on macOS, idle input/output on Linux. A call the system refuses never stops the child.
/// @see https://man7.org/linux/man-pages/man2/setpriority.2.html
#[cfg(unix)]
pub fn lower_build(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    unsafe extern "C" {
        fn setpriority(which: i32, who: u32, priority: i32) -> i32;
        #[cfg(target_os = "linux")]
        fn syscall(number: i64, ...) -> i64;
    }
    let plan = build_plan();
    unsafe {
        command.pre_exec(move || {
            setpriority(0, 0, plan.nice);
            #[cfg(target_os = "macos")]
            if plan.background { setpriority(4, 0, 0x1000); }
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            if plan.idle_io { syscall(251, 1_i64, 0_i64, 3_i64 << 13); }
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            if plan.idle_io { syscall(30, 1_i64, 0_i64, 3_i64 << 13); }
            Ok(())
        });
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
