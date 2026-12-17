//! 🔒️ The in-use registry verdict of the cache collectors: a path is in use when a live pin, a lease or a symlink consumer claims it, anything below it or a directory above it.
//! @see 🧬️schema/🔣️.json (the kinds, the texts in en and de and the recorded vectors)

/// 🔖️ The kinds of claim in their declared order; the first one that hits names the verdict.
pub const KINDS: [&str; 3] = ["live-pin", "lease", "symlink-consumer"];

/// 🔖️ One claim on a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim { pub kind: String, pub target: String }

/// ⚖️ The verdict on one path: `("delete", "free")` or `("keep", <kind>)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict { pub action: &'static str, pub reason: String }

fn segments(path: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in path.replace('\\', "/").split('/') {
        match part { "" | "." => {} ".." => { out.pop(); } other => out.push(other.to_owned()) }
    }
    out
}

fn covers(outer: &[String], inner: &[String]) -> bool { outer.len() <= inner.len() && outer.iter().zip(inner).all(|(a, b)| a == b) }

/// 🧭️ Tells whether a path is in use; pure, equal to the TypeScript module and the Python oracle on every recorded vector.
pub fn verdict(path: &str, claims: &[Claim]) -> Verdict {
    let own = segments(path);
    let hits: Vec<&str> = claims.iter().filter(|claim| { let target = segments(&claim.target); covers(&target, &own) || covers(&own, &target) }).map(|claim| claim.kind.as_str()).collect();
    for kind in KINDS { if hits.contains(&kind) { return Verdict { action: "keep", reason: kind.to_owned() }; } }
    Verdict { action: "delete", reason: "free".to_owned() }
}
