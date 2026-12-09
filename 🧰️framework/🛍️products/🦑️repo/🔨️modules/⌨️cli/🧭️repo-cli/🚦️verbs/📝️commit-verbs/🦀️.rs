//! 📝️ The `commit` and `micro-commit` verbs: thin fronts for the commit workflow crate.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_commit::clock::Moment;
use semio_framework_repo_commit::git::{Cancel, Git, SystemGit};
use semio_framework_repo_commit::metrics::scan::Progress;
use semio_framework_repo_commit::session::Session;
use semio_framework_repo_commit::texts::text;
use std::io::{IsTerminal, Read};
use std::sync::Arc;

fn run(invocation: &mut Invocation<'_>, workflow: fn(&mut Session<'_>, &[String]) -> i32) -> Result<(), CliError> {
    let control = invocation.control();
    let cancel: Cancel = control.as_ref().map_or_else(|| Arc::new(|| false) as Cancel, |control| control.cancelled.clone());
    let language = control.as_ref().map_or("en", |control| control.language);
    let git = Git::open(Arc::new(SystemGit), &invocation.root(), cancel);
    let segments: Vec<String> = invocation.args().to_vec();
    let interactive = invocation.is_tty;
    let mut stdin = move || {
        let mut body = String::new();
        if !std::io::stdin().is_terminal() {
            std::io::stdin().read_to_string(&mut body).map_err(|error| format!("stdin: {error}"))?;
        }
        Ok(body)
    };
    let progress: Progress = Arc::new(move |phase, done, total| {
        if interactive && done != 0 {
            eprintln!("{}", text("run.progress", language, &[("phase", phase.to_owned()), ("done", done.to_string()), ("total", total.to_string())]));
        }
    });
    let mut session = Session { git, language, out: &mut *invocation.out, err: &mut *invocation.err, input: &mut stdin, progress: Some(progress), now: Moment::now() };
    match workflow(&mut session, &segments) {
        0 => Ok(()),
        code => Err(CliError::Exit(code)),
    }
}

pub fn commit(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    run(invocation, semio_framework_repo_commit::run_commit::run_commit)
}

pub fn micro_commit(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    run(invocation, semio_framework_repo_commit::micro_commit::run_micro_commit)
}
