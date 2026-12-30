"""🔧 Preserve the current fallible roster reader while refreshing the review overlay."""
import difflib,hashlib,sys
from pathlib import Path

ticket=Path(sys.argv[1])
generated=ticket/"🗑️generated"
name="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs"
raw=(generated/"native-worker-policy-refusal-1250.patch").read_bytes()
if hashlib.sha256(raw).hexdigest()!="8088f351fe67a13063fdc2e7405e35cbfe83b9fe79c810ad8a82f552e2344ece":
    raise ValueError("review input moved")
text=raw.decode()
start=text.index(f"--- a/{name}\n")
end=text.index("\n--- a/",start)+1
before=Path(name).read_text()
init_start=before.index("static SCHEMA: LazyLock<Value>")
init_end=before.index("static ROLES_SCHEMA:",init_start)
current=before[init_start:init_end]
if current.count("include_str!")!=2 or "policy-roster-missing" not in before or "checked_add(duration)" not in before:
    raise ValueError("current roster preimage differs")
after=before[:init_start]+'''const SCHEMA_BYTES: &str = include_str!("🔣️.json");
const READINESS_BYTES: &str = include_str!("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(SCHEMA_BYTES).unwrap_or(Value::Null));
static READINESS_SCHEMA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(READINESS_BYTES).unwrap_or(Value::Null));
'''+before[init_end:]
anchor='''pub(super) fn roster_deadline() -> Result<Duration, RosterPolicyError> {
    roster_deadline_from(&SCHEMA)
}
'''
if after.count(anchor)!=1:
    raise ValueError("ambiguous roster validation boundary")
after=after.replace(anchor,anchor+'''
/// 🔏️ Returns the exact validated roster and readiness policy digests.
pub(super) fn embedded_policy_digests() -> Result<(String, String), String> {
    roster_deadline().map_err(|error| error.code().to_owned())?;
    semio_framework_repo_dashboard_fleet::readiness::validate_worker_read_policy(&READINESS_SCHEMA)?;
    Ok((semio_framework_hash::sha256_hex(SCHEMA_BYTES.as_bytes()), semio_framework_hash::sha256_hex(READINESS_BYTES.as_bytes())))
}

#[cfg(test)]
#[test]
fn roster_and_worker_policy_digests_bind_their_native_documents() {
    let (roster, worker) = embedded_policy_digests().unwrap();
    assert_eq!(roster, semio_framework_hash::sha256_hex(SCHEMA_BYTES.as_bytes()));
    assert_eq!(worker, semio_framework_hash::sha256_hex(READINESS_BYTES.as_bytes()));
}
''')
new_section="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),f"a/{name}",f"b/{name}"))
out=generated/"native-worker-policy-refusal-1251.patch"
with out.open("x") as f:
    f.write(text[:start]+new_section+text[end:])
print(hashlib.sha256(out.read_bytes()).hexdigest())
