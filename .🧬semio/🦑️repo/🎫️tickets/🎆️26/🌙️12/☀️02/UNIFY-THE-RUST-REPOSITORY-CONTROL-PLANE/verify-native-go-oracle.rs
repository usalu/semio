use semio_framework_repo_library_build_unit_exec as action;
use std::{collections::BTreeMap,path::Path,process::Command};

fn main() -> Result<(), i32> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let directory = Path::new(&args[0]);
    let executable = &args[1];
    let runner = |cwd: &Path, argv: &[String], environment: &BTreeMap<&str, &str>, expected: &str| {
        let version = Command::new(executable).arg("version").output().map_err(|_| 2)?;
        assert_eq!(String::from_utf8_lossy(&version.stdout).trim(), expected);
        let output = Command::new(executable).args(argv).current_dir(cwd).envs(environment).output().map_err(|_| 2)?;
        let mut bytes=output.stdout;
        bytes.extend(output.stderr);
        Ok((output.status.success(), String::from_utf8_lossy(&bytes).into_owned()))
    };
    let command = ["units".to_owned(), "exec".to_owned()].into_iter().chain(args[2..].iter().cloned()).collect::<Vec<_>>();
    let options = action::arguments(&command).ok_or(2)?;
    let result = action::prepare(directory, options, "en", &|| false, &|_| (), &|_,_,_,_| Err(2), &runner)?;
    result.publish(&|| false)?;
    println!("{}", result.message);
    println!("{}", result.diagnostics);
    if result.success { Ok(()) } else { Err(1) }
}
