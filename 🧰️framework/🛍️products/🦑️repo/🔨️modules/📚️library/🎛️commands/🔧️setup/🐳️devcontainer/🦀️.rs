//! 🐳️ `setup devcontainer <start|attach>`: the devcontainer lifecycle `.devcontainer/devcontainer.json` runs. Start: the headless display `DISPLAY` names, emoji font fallback, ownership of the persisted home volumes and submodules, Claude Code auth storage, git `safe.directory` and the SSH commit-signing agent. Attach: the optional F3D viewer. Every external program runs through one injected [`Lifecycle`] (one argv, never a shell), so each step is exercised against a recording host on any machine; failures of optional steps are reported and never block the container.
//! @see https://containers.dev/implementors/json_reference/#lifecycle-scripts
//! @see ../../../⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🧫️fixtures/🔁️lifecycle/🔣️.json
//! @see 🏷️texts/🔣️.json

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🏷️texts/🔣️.json")).expect("devcontainer text catalog"));
static F3D: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../⚡️caching/📦️artifacts/🐳️containers/🔁️lifecycle/📦️f3d-policy.json")).expect("f3d policy"));

/// 🔤️ The fontconfig fallback that puts Noto Color Emoji behind every generic family, written to `/etc/fonts/local.conf`.
pub const EMOJI_FONTCONFIG: &str = include_str!("🔤️fontconfig.xml");
/// 🔒️ The home directories the devcontainer persists in named volumes, which Docker creates owned by root.
pub const PERSISTED_HOME_DIRECTORIES: [&str; 5] = [".cache", ".claude", ".codex", ".config", ".config/F3D"];
/// 🔐️ The shell hook that makes every interactive shell reuse the signing agent.
pub const SSH_AGENT_SHELL_BLOCK: &str = "\n#region 🔐️SemioSshAgent\nif [ -f \"$HOME/.ssh/semio-ssh-agent.env\" ]; then\n  . \"$HOME/.ssh/semio-ssh-agent.env\" >/dev/null 2>&1 || true\nfi\n#endregion 🔐️SemioSshAgent\n";
const SSH_AGENT_MARKER: &str = "#region 🔐️SemioSshAgent";

/// 📟️ What one external program answered.
#[derive(Debug, Clone, Default)]
pub struct Answer { pub status: i32, pub stdout: String, pub stderr: String }

/// 🎚️ How one program runs: standard input, working directory, extra environment and whether it outlives the call.
#[derive(Debug, Clone, Default)]
pub struct Options { pub input: Option<String>, pub environment: Vec<(String, String)>, pub background: bool }

/// 🧩️ Everything the lifecycle touches outside plain files: programs, downloads and the log.
pub trait Lifecycle {
    /// 🏃️ Runs one program; a program that cannot start answers status -1.
    fn run(&self, command: &str, arguments: &[String], options: &Options) -> Answer;
    /// 📥️ Downloads a URL to a file.
    fn download(&self, url: &str, destination: &Path) -> Result<(), String>;
    /// 🔎️ Reads a JSON document from a URL.
    fn fetch_json(&self, url: &str) -> Result<Value, String>;
    /// 📦️ Runs `apt-get` without waiting for a password; `false` when it fails.
    fn apt(&self, arguments: &[String]) -> bool;
    /// 🖨️ Reports one line.
    fn log(&self, line: &str);
}

/// 🗂️ Where the lifecycle works: the checkout, the container user's home, its account, the environment and the CPU in Node vocabulary.
pub struct Context<'a> {
    pub workspace: &'a Path,
    pub home: &'a Path,
    pub user: &'a str,
    pub language: &'a str,
    pub architecture: &'a str,
    pub environment: &'a dyn Fn(&str) -> Option<String>,
    pub cancelled: &'a dyn Fn() -> bool,
}

/// 🖨️ Renders one catalog message in a language.
pub fn text(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    let mut message = TEXTS[key][language].as_str().map_or_else(|| format!("devcontainer.{key}"), str::to_owned);
    for (name, value) in values { message = message.replace(&format!("{{{name}}}"), value); }
    message
}

fn args(words: &[&str]) -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() }

fn sudo(host: &dyn Lifecycle, words: &[&str]) -> Answer {
    let mut all = vec!["-n".to_owned()];
    all.extend(args(words));
    host.run("sudo", &all, &Options::default())
}

impl Context<'_> {
    fn say(&self, host: &dyn Lifecycle, key: &str, values: &[(&str, &str)]) { host.log(&text(key, self.language, values)); }
    fn path(&self, base: &Path, name: &str) -> String { base.join(name).to_string_lossy().into_owned() }
}

/// 🏛️ The Debian and F3D architecture names of an architecture in Node vocabulary, `None` where the tool has no build.
pub fn tool_architectures(architecture: &str) -> (Option<&'static str>, Option<&'static str>) {
    match architecture { "x64" => (Some("amd64"), Some("x86_64")), "arm64" => (Some("arm64"), Some("arm64")), _ => (None, None) }
}

/// 🔗️ The download URL of the first asset of a GitHub release whose name ends with `suffix`.
pub fn release_asset_url(release: &Value, suffix: &str) -> Option<String> {
    release["assets"].as_array()?.iter().find_map(|asset| {
        asset["name"].as_str().filter(|name| name.ends_with(suffix))?;
        asset["browser_download_url"].as_str().map(str::to_owned)
    })
}

/// 🛡️ The paths git must trust that the global configuration does not list yet, so a restart never appends duplicates.
pub fn missing_safe_directories(listed: &[String], required: &[String]) -> Vec<String> {
    let mut seen: Vec<&str> = listed.iter().map(|path| path.trim()).collect();
    let mut missing = Vec::new();
    for path in required { if !seen.contains(&path.as_str()) { seen.push(path); missing.push(path.clone()); } }
    missing
}

/// 🧱️ `rc` with the signing-agent shell hook appended exactly once.
pub fn with_ssh_agent_shell_block(rc: &str) -> String { if rc.contains(SSH_AGENT_MARKER) { rc.to_owned() } else { format!("{rc}{SSH_AGENT_SHELL_BLOCK}") } }

/// 🧭️ The submodule paths `.gitmodules` declares, from git's own configuration parser.
pub fn submodule_paths(host: &dyn Lifecycle, workspace: &Path) -> Vec<String> {
    let file = workspace.join(".gitmodules");
    if !file.exists() { return Vec::new(); }
    let answer = host.run("git", &args(&["config", "-f", &file.to_string_lossy(), "--get-regexp", "^submodule\\..*\\.path$"]), &Options::default());
    answer.stdout.lines().map(|line| line.trim().split_whitespace().skip(1).collect::<Vec<_>>().join(" ")).filter(|path| !path.is_empty()).collect()
}

/// 🖋️ Installs the emoji fontconfig system-wide and rebuilds the font cache.
pub fn configure_emoji_fonts(host: &dyn Lifecycle, context: &Context<'_>) -> bool {
    let written = sudo(host, &["mkdir", "-p", "/etc/fonts"]).status == 0
        && host.run("sudo", &args(&["-n", "tee", "/etc/fonts/local.conf"]), &Options { input: Some(EMOJI_FONTCONFIG.to_owned()), ..Options::default() }).status == 0;
    let cached = written && sudo(host, &["fc-cache", "-f"]).status == 0;
    context.say(host, if cached { "emojiFonts" } else { "emojiFontsFailed" }, &[]);
    cached
}

/// 🏠️ Hands every persisted home volume and every submodule checkout to the container user.
pub fn own_persisted_state(host: &dyn Lifecycle, context: &Context<'_>) {
    let owner = format!("{0}:{0}", context.user);
    for directory in PERSISTED_HOME_DIRECTORIES { sudo(host, &["chown", "-R", &owner, &context.path(context.home, directory)]); }
    for path in submodule_paths(host, context.workspace) { sudo(host, &["chown", "-R", &owner, &context.path(context.workspace, &path)]); }
    context.say(host, "ownership", &[]);
}

fn is_symlink(path: &Path) -> bool { std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) }

fn link(target: &Path, at: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, at);
    #[cfg(windows)]
    return std::os::windows::fs::symlink_file(target, at).or_else(|_| std::fs::hard_link(target, at));
}

/// 🤖️ Keeps Claude Code's `~/.claude.json` (and its backup) inside the persisted `~/.claude` volume and links it back: a plain file left at the home path moves into the volume unless the volume already holds one.
pub fn normalize_claude_auth(home: &Path) -> std::io::Result<()> {
    let directory = home.join(".claude");
    std::fs::create_dir_all(&directory)?;
    for name in [".claude.json", ".claude.json.backup"] {
        let (stored, at) = (directory.join(name), home.join(name));
        if at.exists() && !is_symlink(&at) {
            if stored.exists() { std::fs::remove_file(&at)?; } else if std::fs::rename(&at, &stored).is_err() { std::fs::copy(&at, &stored)?; std::fs::remove_file(&at)?; }
        }
        if stored.exists() && !at.exists() && !is_symlink(&at) { link(&stored, &at)?; }
    }
    Ok(())
}

/// 📂️ Adds the missing `safe.directory` entries to the container user's global git configuration.
pub fn mark_safe_directories(host: &dyn Lifecycle, context: &Context<'_>) {
    let listed: Vec<String> = host.run("git", &args(&["config", "--global", "--get-all", "safe.directory"]), &Options::default()).stdout.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect();
    let mut required = vec![context.workspace.to_string_lossy().into_owned()];
    required.extend(submodule_paths(host, context.workspace).iter().map(|path| context.path(context.workspace, path)));
    for path in missing_safe_directories(&listed, &required) { host.run("git", &args(&["config", "--global", "--add", "safe.directory", &path]), &Options::default()); }
    context.say(host, "safeDirectories", &[]);
}

/// 🔏️ With `~/.ssh/id_ed25519_signing.pub` present: SSH commit and tag signing in the global git configuration, one agent on a fixed socket (its environment in an owner-only file) and the shell hook; the key itself is unlocked by the person.
pub fn configure_ssh_signing(host: &dyn Lifecycle, context: &Context<'_>) -> std::io::Result<bool> {
    let ssh = context.home.join(".ssh");
    let (key, socket, environment) = (ssh.join("id_ed25519_signing"), ssh.join("semio-ssh-agent.sock"), ssh.join("semio-ssh-agent.env"));
    let public = PathBuf::from(format!("{}.pub", key.display()));
    if !public.exists() { context.say(host, "signingMissing", &[]); return Ok(false); }
    let (key_text, public_text, socket_text) = (key.to_string_lossy().into_owned(), public.to_string_lossy().into_owned(), socket.to_string_lossy().into_owned());
    if key.exists() { host.run("chmod", &args(&["600", &key_text]), &Options::default()); }
    host.run("chmod", &args(&["644", &public_text]), &Options::default());
    for (name, value) in [("gpg.format", "ssh"), ("gpg.ssh.program", "ssh-keygen"), ("user.signingkey", public_text.as_str()), ("commit.gpgsign", "true"), ("tag.gpgsign", "true")] {
        host.run("git", &args(&["config", "--global", name, value]), &Options::default());
    }
    let agent = Options { environment: vec![("SSH_AUTH_SOCK".to_owned(), socket_text.clone())], ..Options::default() };
    let alive = socket.exists() && host.run("ssh-add", &args(&["-l"]), &agent).status != 2;
    if !alive {
        std::fs::create_dir_all(&ssh)?;
        #[cfg(unix)]
        std::fs::set_permissions(&ssh, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
        let _ = std::fs::remove_file(&socket);
        let started = host.run("ssh-agent", &args(&["-a", &socket_text, "-s"]), &Options::default());
        let pid: String = started.stdout.split("SSH_AGENT_PID=").nth(1).map(|rest| rest.chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
        std::fs::write(&environment, format!("export SSH_AUTH_SOCK={socket_text}\nexport SSH_AGENT_PID={pid}\n"))?;
        #[cfg(unix)]
        std::fs::set_permissions(&environment, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    }
    let rc = context.home.join(".bashrc");
    std::fs::write(&rc, with_ssh_agent_shell_block(&std::fs::read_to_string(&rc).unwrap_or_default()))?;
    context.say(host, "signingConfigured", &[]);
    let fingerprint = host.run("ssh-keygen", &args(&["-lf", &public_text]), &Options::default()).stdout.split_whitespace().nth(1).unwrap_or_default().to_owned();
    if fingerprint.is_empty() || !host.run("ssh-add", &args(&["-l"]), &agent).stdout.contains(&fingerprint) { context.say(host, "signingUnlock", &[("key", &key_text)]); }
    Ok(true)
}

/// 🖥️ Starts the headless X server `DISPLAY` names when that socket is not already present; a missing server is reported and does not stop the container.
pub fn ensure_headless_display(host: &dyn Lifecycle, context: &Context<'_>) {
    let display = (context.environment)("DISPLAY").unwrap_or_default();
    let Some(number) = display.strip_prefix(':').filter(|number| !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit())) else { return };
    if host.run("test", &args(&["-S", &format!("/tmp/.X11-unix/X{number}")]), &Options::default()).status == 0 { return; }
    let started = host.run("Xvfb", &args(&[&display, "-screen", "0", "1920x1080x24", "-nolisten", "tcp"]), &Options { background: true, ..Options::default() });
    context.say(host, if started.status == 0 { "displayReady" } else { "displayFailed" }, &[("display", &display)]);
}

/// ▶️ `setup devcontainer start`: display, ownership, fonts, Claude auth storage, git trust and commit signing.
pub fn start(host: &dyn Lifecycle, context: &Context<'_>) -> Result<(), String> {
    ensure_headless_display(host, context);
    own_persisted_state(host, context);
    configure_emoji_fonts(host, context);
    normalize_claude_auth(context.home).map_err(|error| error.to_string())?;
    context.say(host, "claudeAuth", &[]);
    mark_safe_directories(host, context);
    configure_ssh_signing(host, context).map_err(|error| error.to_string())?;
    context.say(host, "environmentReady", &[]);
    Ok(())
}

fn install_debian_package(host: &dyn Lifecycle, context: &Context<'_>, url: Option<&str>, name: &str) -> Option<bool> {
    let install = |package: &str| -> Option<bool> {
        if (context.cancelled)() { return None; }
        host.apt(&args(&["update"]));
        if (context.cancelled)() { return None; }
        let mut words = args(&["install", "-y"]);
        if url.is_none() { words.push("--no-install-recommends".to_owned()); }
        words.push(package.to_owned());
        Some(host.apt(&words))
    };
    let Some(url) = url else { return install(name) };
    let directory = std::env::temp_dir().join(format!("semio-devcontainer-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos())));
    std::fs::create_dir_all(&directory).ok()?;
    let file = directory.join(format!("{name}.deb"));
    let result = host.download(url, &file).ok().and_then(|()| install(&file.to_string_lossy()));
    let _ = std::fs::remove_dir_all(&directory);
    Some(result.unwrap_or(false))
}

/// 📦️ Installs the viewer through the distribution archive for ARM64 and the published Debian asset on x64; `None` when cancelled.
pub fn install_f3d(host: &dyn Lifecycle, context: &Context<'_>) -> Option<()> {
    if (context.cancelled)() { return None; }
    let name = F3D["name"].as_str().unwrap_or("f3d");
    if host.run(name, &args(&["--version"]), &Options::default()).status == 0 { return Some(()); }
    let (Some(debian), Some(f3d)) = tool_architectures(context.architecture) else {
        context.say(host, "f3dUnsupported", &[("arch", context.architecture)]);
        return Some(());
    };
    let distribution = F3D["distributionArchitectures"].as_array().is_some_and(|rows| rows.iter().any(|row| row == debian));
    let url = if distribution { None } else {
        let release = host.fetch_json(F3D["upstream"].as_str().unwrap_or_default()).unwrap_or(Value::Null);
        if (context.cancelled)() { return None; }
        Some(release_asset_url(&release, &format!("Linux-{f3d}.deb")).unwrap_or_else(|| F3D["pinnedAmd64"].as_str().unwrap_or_default().to_owned()))
    };
    let installed = install_debian_package(host, context, url.as_deref(), name)?;
    if (context.cancelled)() { return None; }
    context.say(host, if installed { "f3dInstalled" } else { "f3dFailed" }, &[]);
    Some(())
}

/// 📎️ `setup devcontainer attach`: the optional F3D viewer; `None` when cancelled.
pub fn attach(host: &dyn Lifecycle, context: &Context<'_>) -> Option<()> {
    let skip = (context.environment)("SEMIO_POST_ATTACH_SKIP_TOOL_INSTALL").is_some_and(|value| !value.is_empty());
    if skip { context.say(host, "toolsSkipped", &[]); } else { install_f3d(host, context)?; }
    context.say(host, "attachComplete", &[]);
    Some(())
}

/// 🐳️ Runs one step and returns the process exit code: 130 when cancelled.
pub fn run(host: &dyn Lifecycle, context: &Context<'_>, step: &str) -> Result<i32, String> {
    if (context.cancelled)() { return Ok(130); }
    match step {
        "start" => start(host, context).map(|()| 0),
        "attach" => Ok(if attach(host, context).is_some() { 0 } else { 130 }),
        other => Err(format!("unknown devcontainer step {other}")),
    }
}

/// 🖥️ The operating system.
pub struct System<'a> { pub directory: &'a Path, pub cancelled: &'a dyn Fn() -> bool }

fn can_start(command: &str) -> bool {
    if command.contains('/') || command.contains('\\') { return Path::new(command).is_file(); }
    std::env::var_os("PATH").is_some_and(|paths| std::env::split_paths(&paths).any(|directory| directory.join(command).is_file()))
}

impl System<'_> {
    fn wait(&self, mut child: std::process::Child, budget: std::time::Duration) -> Option<std::process::ExitStatus> {
        let started = std::time::Instant::now();
        loop {
            if let Ok(Some(status)) = child.try_wait() { return Some(status); }
            if (self.cancelled)() || started.elapsed() >= budget { let _ = child.kill(); let _ = child.wait(); return None; }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    fn curl(&self, arguments: &[&str], budget: u64) -> Result<std::process::Output, String> {
        let child = semio_framework_repo_workspace::spawn_command("curl").args(["-fsSL", "--max-time", &budget.to_string()]).args(arguments).current_dir(self.directory).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().map_err(|error| error.to_string())?;
        let output = child.wait_with_output().map_err(|error| error.to_string())?;
        if output.status.success() { Ok(output) } else { Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()) }
    }
}

impl Lifecycle for System<'_> {
    fn run(&self, command: &str, arguments: &[String], options: &Options) -> Answer {
        let mut process = semio_framework_repo_workspace::spawn_command(command);
        process.args(arguments).current_dir(self.directory).envs(options.environment.iter().cloned());
        if options.background {
            if !can_start(command) { return Answer { status: -1, stderr: format!("missing {command}"), ..Answer::default() }; }
            process.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            #[cfg(unix)]
            std::os::unix::process::CommandExt::process_group(&mut process, 0);
            return match process.spawn() { Ok(_) => Answer::default(), Err(error) => Answer { status: -1, stderr: error.to_string(), ..Answer::default() } };
        }
        process.stdin(if options.input.is_some() { std::process::Stdio::piped() } else { std::process::Stdio::null() }).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        let Ok(mut child) = process.spawn() else { return Answer { status: -1, stderr: format!("missing {command}"), ..Answer::default() } };
        if let (Some(input), Some(mut stdin)) = (&options.input, child.stdin.take()) { let _ = std::io::Write::write_all(&mut stdin, input.as_bytes()); }
        match child.wait_with_output() {
            Ok(output) => Answer { status: output.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&output.stdout).into_owned(), stderr: String::from_utf8_lossy(&output.stderr).into_owned() },
            Err(error) => Answer { status: -1, stderr: error.to_string(), ..Answer::default() },
        }
    }

    fn download(&self, url: &str, destination: &Path) -> Result<(), String> { self.curl(&["-o", &destination.to_string_lossy(), url], 300).map(|_| ()) }

    fn fetch_json(&self, url: &str) -> Result<Value, String> {
        let output = self.curl(&["-H", "accept: application/vnd.github+json", url], 60)?;
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
    }

    fn apt(&self, arguments: &[String]) -> bool {
        let timeout = F3D["aptNetworkSeconds"].as_u64().unwrap_or(30);
        let budget = std::time::Duration::from_millis(F3D["aptCommandMilliseconds"].as_u64().unwrap_or(300_000));
        let words = ["-n", "env", "DEBIAN_FRONTEND=noninteractive", "apt-get", "-o", "Acquire::Retries=0", "-o", &format!("Acquire::http::Timeout={timeout}"), "-o", &format!("Acquire::https::Timeout={timeout}")].map(str::to_owned);
        let Ok(child) = semio_framework_repo_workspace::spawn_command("sudo").args(words).args(arguments).current_dir(self.directory).stdin(std::process::Stdio::null()).spawn() else { return false };
        self.wait(child, budget).is_some_and(|status| status.success())
    }

    fn log(&self, line: &str) { println!("{line}"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
