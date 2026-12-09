//! 🎬️ One command run: the repository, the language, the streams and the progress sink.

use super::clock::Moment;
use super::git::Git;
use super::metrics::scan::Progress;
use super::texts::{render, text, Failure};
use std::io::Write;

/// 🎬️ Everything a commit command needs from its caller.
pub struct Session<'a> {
    pub git: Git,
    pub language: &'static str,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    pub input: &'a mut dyn FnMut() -> Result<String, String>,
    pub progress: Option<Progress>,
    pub now: Moment,
}

impl Session<'_> {
    /// 📢️ Says one catalog line on the diagnostic stream.
    pub fn say(&mut self, key: &str, values: &[(&str, String)]) {
        let line = text(key, self.language, values);
        self.line(&line);
    }

    /// 📝️ Writes one diagnostic line.
    pub fn line(&mut self, line: &str) {
        let _ = writeln!(self.err, "{line}");
    }

    /// 🖨️ Reports a failure in the session language and answers its exit code.
    pub fn fail(&mut self, failure: &Failure) -> i32 {
        let line = render(failure, self.language);
        self.line(&line);
        if matches!(failure, Failure::Cancelled) { 130 } else { 1 }
    }

    /// 🧯️ Reports a failed command line: its error text, else its output, else a fallback.
    pub fn git_failure(&mut self, run: &super::git::GitRun, fallback: &str) -> i32 {
        let pick = if run.stderr.is_empty() { &run.stdout } else { &run.stderr };
        let said = String::from_utf8_lossy(pick).trim().to_owned();
        self.line(if said.is_empty() { fallback } else { &said });
        if run.status > 0 { run.status } else { 1 }
    }

    /// 📥️ Reads the body from a file or the input stream.
    pub fn read_body(&mut self, file: Option<&str>) -> Result<String, String> {
        match file {
            Some(file) => {
                let path = if std::path::Path::new(file).is_absolute() { std::path::PathBuf::from(file) } else { self.git.root.join(file) };
                std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
            }
            None => (self.input)(),
        }
    }

    /// 📤️ Writes the result to standard output with exactly one trailing newline.
    pub fn emit(&mut self, message: &str) {
        let _ = self.out.write_all(message.as_bytes());
        if !message.ends_with('\n') { let _ = self.out.write_all(b"\n"); }
    }
}
