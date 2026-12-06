//! 🧊 Identifies Cargo lockfile queries using the registered command and argument policy.
use serde_json::Value;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("Cargo grant schema");
    schema["definitions"]["Policy"]["const"].clone()
});

fn listed(field: &str, word: &str) -> bool {
    POLICY[field].as_array().expect("Cargo grant word list").iter().any(|item| item == word)
}

fn subcommand(head: &[String]) -> Option<&str> {
    let mut words = head.iter().map(String::as_str);
    loop {
        match words.next() {
            None => return None,
            Some(word) if listed("globalValueFlags", word) => { words.next(); }
            Some(word) if word.starts_with(['-', '+']) => {}
            Some(command) => return Some(command),
        }
    }
}

/// 📴 Recognizes lockfile resolution with both frozen inputs and offline access.
pub fn frozen_lock_query(args: &[String]) -> bool {
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    let Some(command) = subcommand(head) else {return false;};
    if command != "metadata" && !listed("lockCommands", command) { return false; }
    let mut locked = false;
    let mut offline = false;
    let mut options = head.iter().map(String::as_str);
    while let Some(word) = options.next() {
        match word {
            "--frozen" => return true,
            "--locked" => locked = true,
            "--offline" => offline = true,
            flag if listed("globalValueFlags", flag) || matches!(flag, "--format-version" | "--filter-platform") => { options.next(); }
            _ => {}
        }
    }
    locked && offline
}

fn job_number(word: &str) -> Option<u64> {
    let word = word.trim();
    let radix = [("0x",16),("0o",8),("0b",2)].into_iter().find(|(prefix,_)|
        word.get(..2).is_some_and(|head| head.eq_ignore_ascii_case(prefix)));
    let n = if let Some((_, radix)) = radix {
        u64::from_str_radix(&word[2..], radix).ok()?
    } else {
        let n = word.parse::<f64>().ok()?;
        if n.fract() != 0.0 || n <= 0.0 || n >= (1u64 << 53) as f64 { return None; }
        n as u64
    };
    (n > 0 && n < 1u64 << 53).then_some(n)
}

/// 🧮 Resolves Cargo's job preference before applying the measured memory limit.
pub fn preferred_jobs(args: &[String], environment: Option<&str>, cores: u64) -> u64 {
    let mut value = None;
    let mut words = args.iter().map(String::as_str).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if listed("jobsFlags",word) {
            value = words.next();
        } else if let Some(number) = word.strip_prefix("--jobs=") {
            value = Some(number);
        } else if let Some(number) = word.strip_prefix("-j").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            value = Some(number);
        }
    }
    value.or(environment).and_then(job_number).unwrap_or(cores.max(1))
}

/// 🪜 Resolves each estimate class, beginning with Cargo and ending with its first package or workspace.
pub fn lineage(args: &[String]) -> Option<Vec<String>> {
    let head=&args[..args.iter().position(|word|word=="--").unwrap_or(args.len())];
    let mut part=None;
    for (i,word) in head.iter().enumerate() {
        part=if matches!(word.as_str(),"-p"|"--package"){head.get(i+1).map(String::as_str)}
            else if let Some(package)=word.strip_prefix("--package="){Some(package)}
            else if listed("workspaceFlags",word){POLICY["workspaceClass"].as_str()}else{None};
        if part.is_some(){break;}
    }
    let mut names=vec![POLICY["operation"].as_str()?.to_owned()];
    let maximum=POLICY["partMaximumLength"].as_u64()? as usize;
    for name in [subcommand(head),part].into_iter().flatten().filter(|name|!name.is_empty()) {
        let mut clean=String::new();
        let mut spacing=false;
        for c in name.chars() {
            let space=c.is_whitespace() && c!='\u{85}' || c=='\u{feff}';
            if !space || !spacing {clean.push(if space{'_'}else{c});}
            spacing=space;
        }
        let class=String::from_utf16(&clean.encode_utf16().take(maximum).collect::<Vec<_>>()).ok()?;
        names.push(format!("{}:{class}",names.last()?));
    }
    Some(names)
}

/// 📏 Returns the declared minimum per compiler unit.
pub fn typical_megabytes()->u64 { POLICY["typicalUnitMegabytes"].as_u64().expect("Cargo typical unit") }

/// 🧱 Bounds requested compiler jobs against the largest registered units first.
pub fn units_fitting(megabytes:u64)->u64 {
    let mut peaks:Vec<_>=POLICY["unitPeakClasses"].as_array().expect("Cargo unit peaks").iter()
        .map(|unit|unit["megabytes"].as_u64().expect("Cargo unit peak size")).collect();
    peaks.sort_unstable_by(|left,right|right.cmp(left));
    let mut count=0;
    let mut remaining=megabytes;
    for peak in peaks {
        if peak>remaining{return count.max(1);}
        remaining-=peak;
        count+=1;
    }
    (count+remaining/typical_megabytes()).max(1)
}

fn cap_jobs(words: &mut [String], jobs: u64) {
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let limit = |word: &str| job_number(word).unwrap_or(jobs).min(jobs);
    let mut index = 0;
    while index < end {
        let word = &words[index];
        if listed("jobsFlags", word) && index+1 < end {
            index += 1;
            words[index] = limit(&words[index]).to_string();
        } else if let Some(value) = word.strip_prefix("--jobs=") {
            words[index] = format!("--jobs={}",limit(value));
        } else if let Some(value) = word.strip_prefix("-j").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())) {
            words[index] = format!("-j{}",limit(value));
        }
        index += 1;
    }
}

fn pinned_channel(source: &str, triple: &str) -> Option<String> {
    let channel = semio_framework_toml_syntax::string_field(source, "toolchain", "channel")?;
    if channel.is_empty() { return None; }
    let named = ["stable","beta","nightly"].into_iter().any(|name| {
        channel == name || channel.strip_prefix(name).and_then(|s| s.strip_prefix('-')).is_some_and(|date| {
            date.len() == 10 && date.bytes().enumerate().all(|(i,b)| if matches!(i,4|7) {b==b'-'} else {b.is_ascii_digit()})
        })
    });
    Some(if named { format!("{channel}-{triple}") } else { channel })
}

fn nearest_pin(cwd: &std::path::Path) -> std::io::Result<Option<String>> {
    let platform = if cfg!(target_os="macos") {"apple-darwin"} else if cfg!(windows) {"pc-windows-msvc"} else {"unknown-linux-gnu"};
    let triple = format!("{}-{platform}",if cfg!(target_arch="aarch64") {"aarch64"} else {"x86_64"});
    for directory in cwd.ancestors() {
        match std::fs::read_to_string(directory.join("rust-toolchain.toml")) {
            Ok(source) => return Ok(pinned_channel(&source,&triple)),
            Err(error) if error.kind()==std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// 🦀 Keeps the Cargo operand boundary until the actual physical grant sets its job count.
pub struct CargoChild {
    arguments: Vec<String>,
    suffix: Vec<String>,
}

impl CargoChild {
    pub fn new(arguments: &[String], suffix: &[String]) -> Self {
        Self { arguments: arguments.to_owned(), suffix: suffix.to_owned() }
    }

    pub fn configure(self, child: &mut std::process::Command, jobs: u64) -> std::io::Result<()> {
        let environment=Environment::for_command(child,jobs)?;
        self.arguments(child,jobs);
        environment.apply(child);
        Ok(())
    }

    pub fn arguments(mut self,child:&mut std::process::Command,jobs:u64) {
        cap_jobs(&mut self.arguments,jobs);
        child.args(self.arguments).args(self.suffix);
    }
}

/// 🌱 The toolchain and parallelism resolved once for all stages of a Cargo invocation.
pub struct Environment { jobs:u64, pin:Option<String> }

impl Environment {
    pub fn for_command(child:&std::process::Command,jobs:u64)->std::io::Result<Self> {
        if jobs==0 {return Err(std::io::Error::other("Empty Cargo grant"));}
        let pin=if std::env::var_os("RUSTUP_TOOLCHAIN").is_none() {
            let cwd=child.get_current_dir().ok_or_else(||std::io::Error::other("Missing Cargo working directory"))?;
            nearest_pin(cwd)?
        } else {None};
        Ok(Self{jobs,pin})
    }

    pub fn apply(&self,child:&mut std::process::Command) {
        child.env(POLICY["jobsVariable"].as_str().expect("Cargo jobs variable"),self.jobs.to_string());
        if let Some(pin)=&self.pin {child.env("RUSTUP_TOOLCHAIN",pin);}
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_cargo_child_matches_the_portable_grant_cases() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json")).unwrap();
        for row in cases["jobs"].as_array().unwrap() {
            let args:Vec<String>=serde_json::from_value(row["arguments"].clone()).unwrap();
            assert_eq!(preferred_jobs(&args,row["environment"]["CARGO_BUILD_JOBS"].as_str(),row["cores"].as_u64().unwrap()),row["jobs"].as_u64().unwrap());
        }
        for row in cases["lineage"].as_array().unwrap() {
            let args:Vec<String>=serde_json::from_value(row["arguments"].clone()).unwrap();
            assert_eq!(serde_json::json!(lineage(&args)),row["lineage"]);
        }
        for row in cases["memory"].as_array().unwrap() {
            assert_eq!(units_fitting(row["megabytes"].as_u64().unwrap()),row["units"].as_u64().unwrap());
        }
        for row in cases["caps"].as_array().unwrap() {
            let mut words: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
            cap_jobs(&mut words, row["granted"].as_u64().unwrap());
            assert_eq!(serde_json::json!(words), row["capped"], "{}", row["name"]);
        }
        for row in cases["toolchains"].as_array().unwrap() {
            let actual = pinned_channel(row["file"].as_str().unwrap(), row["triple"].as_str().unwrap());
            assert_eq!(serde_json::json!(actual), row["toolchain"], "{}", row["name"]);
        }
    }
}
