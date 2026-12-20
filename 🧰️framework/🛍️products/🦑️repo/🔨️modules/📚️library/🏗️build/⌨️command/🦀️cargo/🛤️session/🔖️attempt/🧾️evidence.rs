//! 🔖 Settlement and output evidence for exactly one owned native Cargo attempt.

const MARKER: &str = "[admission-tempfail] owned-growth ";
const CARGO_TEMPFAIL_STATUS: i32 = 101;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in super::super) struct Proof {
    pub sequence: u64,
    pub source_digest: String,
    pub input_digest: String,
}

fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

impl Proof {
    fn read(line: &str) -> Option<Self> {
        let (_, proof) = line.split_once(MARKER)?;
        let mut words = proof.splitn(4, ' ');
        let sequence = words.next()?.parse().ok()?;
        let source = words.next()?;
        let input = words.next()?;
        let detail = words.next()?;
        ((1..=9_007_199_254_740_991).contains(&sequence) && digest(source) && digest(input) && detail.starts_with("waited ") && !detail.contains(MARKER)).then(|| Self { sequence, source_digest: source.to_owned(), input_digest: input.to_owned() })
    }
}

#[derive(Default)]
pub(in super::super) enum Evidence {
    #[default]
    None,
    Exact(Proof),
    Ambiguous,
}

/// 🚫 Distinguishes plain compiler and tooling errors from known Cargo summary lines.
pub(in super::super) fn plain_foreign(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("error:") && !line.starts_with("error: could not compile ") && !line.contains(MARKER)
}

impl Evidence {
    /// 📑 Collects exact acknowledgements only from the output of this child attempt.
    pub(in super::super) fn observe(&mut self, line: &str, admission_failure: bool) {
        if !admission_failure {
            return;
        }
        match (&*self, Proof::read(line)) {
            (Self::None, Some(proof)) => *self = Self::Exact(proof),
            (Self::Exact(previous), Some(proof)) if previous == &proof => {}
            _ => *self = Self::Ambiguous,
        }
    }

    /// 🎫 Agrees with the settled tree, Cargo's pure admission classification and exact bound source.
    pub(in super::super) fn confirmed(&self, settled: i32, status: i32, pure: bool, cancelled: bool, sequence: u64, source: &str) -> Option<&str> {
        if !pure || cancelled || settled != CARGO_TEMPFAIL_STATUS || status != settled {
            return None;
        }
        let Self::Exact(proof) = self else {
            return None;
        };
        (proof.sequence == sequence && proof.source_digest == source).then_some(proof.input_digest.as_str())
    }
}

/// 📜 Selects one locked manifest from the actual Cargo options, before the operand boundary.
pub(in super::super) fn locked_manifest(cwd: &std::path::Path, arguments: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>) -> Option<std::path::PathBuf> {
    let mut arguments = arguments.into_iter();
    let mut manifest = None;
    let mut locked = false;
    while let Some(word) = arguments.next() {
        let word = word.as_ref();
        if word == "--" {
            break;
        }
        if word == "--locked" || word == "--frozen" {
            locked = true;
        }
        let candidate = if word == "--manifest-path" {
            let path = arguments.next()?;
            let path = path.as_ref();
            if path.is_empty() || path == "--" {
                return None;
            }
            Some(cwd.join(path))
        } else {
            word.to_str().and_then(|word| word.strip_prefix("--manifest-path=")).map(|path| cwd.join(path))
        };
        if let Some(path) = candidate {
            if path == cwd || manifest.replace(path).is_some() {
                return None;
            }
        }
    }
    locked.then(|| manifest.unwrap_or_else(|| cwd.join("Cargo.toml")))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
