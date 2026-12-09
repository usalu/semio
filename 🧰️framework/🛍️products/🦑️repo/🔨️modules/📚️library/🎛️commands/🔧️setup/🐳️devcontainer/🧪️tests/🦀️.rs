use super::*;
use std::cell::RefCell;

const FIXTURE: &str = include_str!("../../../../⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🧫️fixtures/🔁️lifecycle/🔣️.json");
const INSTALLS: &str = include_str!("../../../../⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🧫️fixtures/🔁️lifecycle/f3d-install.json");

struct Recording {
    calls: RefCell<Vec<Vec<String>>>,
    inputs: RefCell<Vec<(String, String)>>,
    backgrounds: RefCell<Vec<String>>,
    lines: RefCell<Vec<String>>,
    downloads: RefCell<Vec<String>>,
    release: Value,
    answer: Box<dyn Fn(&str, &[String]) -> Option<Answer>>,
    apt_result: bool,
}

impl Recording {
    fn new(answer: impl Fn(&str, &[String]) -> Option<Answer> + 'static) -> Self {
        Self { calls: RefCell::default(), inputs: RefCell::default(), backgrounds: RefCell::default(), lines: RefCell::default(), downloads: RefCell::default(), release: Value::Null, answer: Box::new(answer), apt_result: true }
    }
    fn flat(&self) -> Vec<String> { self.calls.borrow().iter().map(|call| call.join(" ")).collect() }
}

impl Lifecycle for Recording {
    fn run(&self, command: &str, arguments: &[String], options: &Options) -> Answer {
        self.calls.borrow_mut().push(std::iter::once(command.to_owned()).chain(arguments.iter().cloned()).collect());
        if options.background { self.backgrounds.borrow_mut().push(command.to_owned()); }
        if let Some(input) = &options.input { self.inputs.borrow_mut().push((format!("{command} {}", arguments.join(" ")), input.clone())); }
        (self.answer)(command, arguments).unwrap_or_default()
    }
    fn download(&self, url: &str, _: &Path) -> Result<(), String> { self.downloads.borrow_mut().push(url.to_owned()); Ok(()) }
    fn fetch_json(&self, _: &str) -> Result<Value, String> { Ok(self.release.clone()) }
    fn apt(&self, arguments: &[String]) -> bool {
        self.calls.borrow_mut().push(["sudo", "-n", "apt-get"].iter().map(|word| (*word).to_owned()).chain(arguments.iter().cloned()).collect());
        self.apt_result
    }
    fn log(&self, line: &str) { self.lines.borrow_mut().push(line.to_owned()); }
}

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-devcontainer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn context<'a>(workspace: &'a Path, home: &'a Path, architecture: &'a str, environment: &'a dyn Fn(&str) -> Option<String>) -> Context<'a> {
    Context { workspace, home, user: "vscode", language: "en", architecture, environment, cancelled: &|| false }
}

fn fixture() -> Value { serde_json::from_str(FIXTURE).unwrap() }

#[test]
fn the_fontconfig_aliases_and_emoji_matches_follow_the_fixture() {
    let fixture = fixture();
    let document = EMOJI_FONTCONFIG;
    for (family, preferred) in fixture["fontconfig"]["aliases"].as_object().unwrap() {
        let block = document.split("<alias>").skip(1).find(|block| block.contains(&format!("<family>{family}</family>"))).unwrap();
        let names: Vec<&str> = block.split("<prefer>").nth(1).unwrap().split("</prefer>").next().unwrap().split("<family>").skip(1).map(|part| part.split("</family>").next().unwrap()).collect();
        assert_eq!(names, preferred.as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>(), "{family}");
    }
    let emoji = fixture["fontconfig"]["emojiFamily"].as_str().unwrap();
    assert!(document.split("<match").skip(1).all(|block| block.contains(emoji)));
}

#[test]
fn architectures_release_assets_and_safe_directories_follow_the_fixture() {
    let fixture = fixture();
    for row in fixture["architectures"].as_array().unwrap() {
        assert_eq!(tool_architectures(row["arch"].as_str().unwrap()), (row["debian"].as_str(), row["f3d"].as_str()), "{row}");
    }
    for row in fixture["releaseCases"].as_array().unwrap() {
        assert_eq!(release_asset_url(&fixture["release"], row["suffix"].as_str().unwrap()), row["url"].as_str().map(str::to_owned), "{row}");
    }
    let strings = |value: &Value| value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let safe = &fixture["safeDirectories"];
    assert_eq!(missing_safe_directories(&strings(&safe["listed"]), &strings(&safe["required"])), strings(&safe["missing"]));
    let once = with_ssh_agent_shell_block("export PATH=$PATH\n");
    assert_eq!(with_ssh_agent_shell_block(&once), once);
}

#[test]
fn claude_auth_moves_into_the_volume_and_links_back() {
    for row in fixture()["claudeAuth"].as_array().unwrap() {
        let home = sandbox("auth");
        let volume = home.join(".claude");
        std::fs::create_dir_all(&volume).unwrap();
        for (name, content) in row["home"].as_object().unwrap() { std::fs::write(home.join(name), content.as_str().unwrap()).unwrap(); }
        for (name, content) in row["volume"].as_object().unwrap() { std::fs::write(volume.join(name), content.as_str().unwrap()).unwrap(); }
        normalize_claude_auth(&home).unwrap();
        normalize_claude_auth(&home).unwrap();
        for (name, content) in row["expected"].as_object().unwrap() {
            assert_eq!(std::fs::read_to_string(volume.join(name)).unwrap(), content.as_str().unwrap(), "{row}");
            assert_eq!(std::fs::read_link(home.join(name)).unwrap(), volume.join(name), "{row}");
        }
        if row["expected"].as_object().unwrap().is_empty() { assert!(!home.join(".claude.json").exists(), "{row}"); }
        let _ = std::fs::remove_dir_all(home);
    }
}

#[test]
fn a_start_owns_state_trusts_the_checkout_and_never_discards_anything() {
    let fixture = fixture();
    let (home, checkout) = (sandbox("home"), sandbox("checkout"));
    std::fs::write(checkout.join(".gitmodules"), "").unwrap();
    let trusted = format!("{}\n", checkout.display());
    let host = Recording::new(move |command, arguments| {
        let has = |word: &str| arguments.iter().any(|argument| argument == word);
        match command {
            "git" if has("--get-regexp") => Some(Answer { stdout: "submodule.recherche.path ♻️mit-bestand/🔎️recherche\n".into(), ..Answer::default() }),
            "git" if has("--get-all") => Some(Answer { stdout: trusted.clone(), ..Answer::default() }),
            _ => None,
        }
    });
    let environment = |_: &str| None;
    start(&host, &context(&checkout, &home, "x64", &environment)).unwrap();
    let flat = host.flat();
    for directory in PERSISTED_HOME_DIRECTORIES { assert!(flat.contains(&format!("sudo -n chown -R vscode:vscode {}", home.join(directory).display())), "{directory}"); }
    assert!(flat.contains(&format!("sudo -n chown -R vscode:vscode {}", checkout.join("♻️mit-bestand/🔎️recherche").display())));
    assert_eq!(host.inputs.borrow().iter().find(|row| row.0 == "sudo -n tee /etc/fonts/local.conf").map(|row| row.1.as_str()), Some(EMOJI_FONTCONFIG));
    assert_eq!(flat.iter().filter(|call| call.starts_with("git config --global --add safe.directory")).cloned().collect::<Vec<_>>(), [format!("git config --global --add safe.directory {}", checkout.join("♻️mit-bestand/🔎️recherche").display())]);
    for forbidden in fixture["forbiddenCommands"].as_array().unwrap() { assert!(!flat.iter().any(|call| call.contains(forbidden.as_str().unwrap())), "{forbidden}"); }
    assert!(!flat.iter().any(|call| call.starts_with("Xvfb")));
    assert!(host.lines.borrow().contains(&"✅️ Environment ready.".to_owned()));
    let _ = std::fs::remove_dir_all(home);
    let _ = std::fs::remove_dir_all(checkout);
}

#[test]
fn the_headless_display_starts_in_the_background_only_when_its_socket_is_absent() {
    let display = &fixture()["headlessDisplay"];
    let (home, checkout) = (sandbox("display-home"), sandbox("display-checkout"));
    let environment = |name: &str| (name == "DISPLAY").then(|| display["display"].as_str().unwrap().to_owned());
    let cold = Recording::new(|command, _| (command == "test").then(|| Answer { status: 1, ..Answer::default() }));
    start(&cold, &context(&checkout, &home, "x64", &environment)).unwrap();
    let argv: Vec<String> = display["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
    assert_eq!(cold.calls.borrow().iter().find(|call| call[0] == "Xvfb"), Some(&argv));
    assert_eq!(*cold.backgrounds.borrow(), ["Xvfb"]);
    let warm = Recording::new(|_, _| None);
    start(&warm, &context(&checkout, &home, "x64", &environment)).unwrap();
    assert!(!warm.calls.borrow().iter().any(|call| call[0] == "Xvfb"));
    let _ = std::fs::remove_dir_all(home);
    let _ = std::fs::remove_dir_all(checkout);
}

#[test]
fn f3d_follows_the_repository_and_distribution_install_vectors() {
    let environment = |_: &str| None;
    let workspace = sandbox("f3d");
    for row in serde_json::from_str::<Value>(INSTALLS).unwrap().as_array().unwrap() {
        let present = row["present"].as_bool().unwrap();
        let mut host = Recording::new(move |command, _| (command == "f3d").then(|| Answer { status: if present { 0 } else { 1 }, ..Answer::default() }));
        host.release = row["release"].clone();
        let architecture = row["arch"].as_str().unwrap();
        install_f3d(&host, &context(&workspace, &workspace, architecture, &environment)).unwrap();
        assert_eq!(*host.downloads.borrow(), row["download"].as_str().map(str::to_owned).into_iter().collect::<Vec<_>>(), "{row}");
        let install = host.calls.borrow().iter().find(|call| call.starts_with(&["sudo".to_owned(), "-n".to_owned(), "apt-get".to_owned()]) && call.iter().any(|word| word == "install")).and_then(|call| call.last().cloned());
        assert_eq!(install.map(|path| path.rsplit(['/', '\\']).next().unwrap().to_owned()), row["install"].as_str().map(str::to_owned), "{row}");
    }
    let sudo = |host: &Recording| host.calls.borrow().iter().filter(|call| call[0] == "sudo").cloned().collect::<Vec<_>>();
    let missing = Recording::new(|command, _| (command == "f3d").then(|| Answer { status: 1, ..Answer::default() }));
    install_f3d(&missing, &context(&workspace, &workspace, "x64", &environment)).unwrap();
    assert!(sudo(&missing).len() >= 2 && sudo(&missing).iter().all(|call| call[1] == "-n"));
    let mut failing = Recording::new(|command, _| (command == "f3d").then(|| Answer { status: 1, ..Answer::default() }));
    failing.apt_result = false;
    attach(&failing, &context(&workspace, &workspace, "arm64", &environment)).unwrap();
    assert!(failing.lines.borrow().contains(&"⚠️  F3D install failed.".to_owned()));
    assert!(failing.lines.borrow().contains(&"✅️ Post-attach setup complete.".to_owned()));
    let _ = std::fs::remove_dir_all(workspace);
}

#[test]
fn cancellation_stops_the_viewer_install_between_apt_steps() {
    let workspace = sandbox("cancel");
    let environment = |_: &str| None;
    let raised = std::cell::Cell::new(false);
    let host = Recording::new(|command, _| (command == "f3d").then(|| Answer { status: 1, ..Answer::default() }));
    let cancelled = || raised.replace(true);
    let lifecycle = Context { workspace: &workspace, home: &workspace, user: "vscode", language: "en", architecture: "arm64", environment: &environment, cancelled: &cancelled };
    assert_eq!(run(&host, &lifecycle, "attach"), Ok(130));
    assert!(!host.calls.borrow().iter().any(|call| call.iter().any(|word| word == "install")));
    let _ = std::fs::remove_dir_all(workspace);
}

#[test]
fn attach_installs_no_editor_controls_hooks_or_forbidden_programs() {
    let fixture = fixture();
    let owned = &fixture["dashboardOnly"];
    let environment_for = |skip: bool| move |name: &str| (skip && name == "SEMIO_POST_ATTACH_SKIP_TOOL_INSTALL").then(|| "1".to_owned());
    let workspace = sandbox("attach");
    for mode in owned["attachModes"].as_array().unwrap() {
        for program in owned["forbiddenPrograms"].as_array().unwrap() {
            let name = program.as_str().unwrap().to_owned();
            let host = Recording::new(move |command, _| (command == "which").then(|| Answer { stdout: format!("/usr/bin/{name}\n"), ..Answer::default() }));
            let environment = environment_for(mode["skipTools"].as_bool().unwrap());
            attach(&host, &context(&workspace, &workspace, "x64", &environment)).unwrap();
            let forbidden: Vec<&str> = owned["forbiddenPrograms"].as_array().unwrap().iter().chain(owned["forbiddenArgs"].as_array().unwrap()).map(|word| word.as_str().unwrap()).collect();
            assert!(!host.calls.borrow().iter().any(|call| call.iter().any(|word| forbidden.contains(&word.as_str()))), "{mode}");
            assert!(host.lines.borrow().contains(&"✅️ Post-attach setup complete.".to_owned()));
        }
    }
    let _ = std::fs::remove_dir_all(workspace);
}
