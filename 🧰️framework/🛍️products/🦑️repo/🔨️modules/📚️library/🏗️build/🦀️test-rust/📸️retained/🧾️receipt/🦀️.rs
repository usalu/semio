use super::{Selector, Target, cargo_name, lower_hex};
use serde::Deserialize;
use serde_json::{Value, json};

pub const SIGNATURE_LABEL: &str = "retained-rust-execution-v1";

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Compiler {
    generation: String,
    program: String,
    sysroot: String,
    linker: String,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Store {
    allocation: String,
    backing: String,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Capacity {
    id: String,
    parallelism: u16,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Authority {
    platform: String,
    arch: String,
    triple: String,
    compiler: Compiler,
    store: Store,
    capacity: Capacity,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Invocation {
    version: u8,
    worker: String,
    nonce: String,
    selector: Selector,
    binary: String,
    #[serde(rename = "implementationDigest")]
    implementation_digest: String,
    authority: Authority,
}

impl Invocation {
    fn valid(&self) -> bool {
        let Authority { platform, arch, triple, compiler, store, capacity } = &self.authority;
        let worker = self.worker.as_bytes();
        self.version == 1
            && matches!(worker.first(), Some(byte) if byte.is_ascii_alphanumeric())
            && worker.len() <= 64
            && worker.iter().copied().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
            && lower_hex(&self.nonce, 32)
            && self.selector.valid()
            && cargo_name(&self.binary)
            && !self.binary.contains('-')
            && lower_hex(&self.implementation_digest, 64)
            && matches!(platform.as_str(), "darwin" | "linux" | "win32")
            && matches!(arch.as_str(), "arm64" | "x64")
            && triple.len() <= 128
            && triple.contains('-')
            && triple.split('-').all(|segment| !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'))
            && [&compiler.generation, &compiler.program, &compiler.sysroot, &compiler.linker, &store.backing].iter().all(|digest| lower_hex(digest, 64))
            && !store.allocation.is_empty()
            && store.allocation.len() <= 128
            && store.allocation.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            && lower_hex(&capacity.id, 32)
            && (1..=1024).contains(&capacity.parallelism)
    }

    fn material(&self) -> Value {
        let Selector { digest, manifest, package, target, filter, .. } = &self.selector;
        let (kind, name) = match target {
            Target::Lib {} => ("lib", None),
            Target::Test { name } => ("test", Some(name)),
        };
        let Authority { platform, arch, triple, compiler, store, capacity } = &self.authority;
        json!([
            self.version,
            self.worker,
            self.nonce,
            [digest, manifest, package, kind, name, filter],
            self.binary, self.implementation_digest,
            [platform, arch, triple, [&compiler.generation, &compiler.program, &compiler.sysroot, &compiler.linker], [&store.allocation, &store.backing], json!([capacity.id, capacity.parallelism])]
        ])
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Harness {
    verdict: String,
    exit_code: u8,
    executed: u8,
    ignored: u8,
    executable_digest: String,
    terminal_digest: String,
}

impl Harness {
    fn valid(&self) -> bool {
        matches!(self.verdict.as_str(), "passed" | "failed") && (self.verdict == "passed") == (self.exit_code == 0) && self.executed == 1 && self.ignored == 0 && lower_hex(&self.executable_digest, 64) && lower_hex(&self.terminal_digest, 64)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u8,
    invocation: Invocation,
    harness: Harness,
    signature: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Shape,
    Invocation,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SignatureInput {
    pub worker: String,
    pub text: String,
    pub signature: String,
}

/// 🔏️ Returns signature input for one exact expected invocation. Authentication belongs to the fleet verifier.
pub fn signature_input(receipt: &[u8], expected: &[u8]) -> Result<SignatureInput, Refusal> {
    if receipt.len() > 8192 || expected.len() > 8192 {
        return Err(Refusal::Shape);
    }
    let Receipt { version, invocation, harness, signature } = serde_json::from_slice(receipt).map_err(|_| Refusal::Shape)?;
    let expected: Invocation = serde_json::from_slice(expected).map_err(|_| Refusal::Shape)?;
    if version != 1 || !invocation.valid() || !expected.valid() || !harness.valid() || signature.len() != 86 || !signature.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')) || !signature.ends_with(['A', 'Q', 'g', 'w']) {
        return Err(Refusal::Shape);
    }
    if invocation != expected {
        return Err(Refusal::Invocation);
    }
    let text = json!([invocation.material(), [harness.verdict, harness.exit_code, harness.executed, harness.ignored, harness.executable_digest, harness.terminal_digest]]).to_string();
    Ok(SignatureInput { worker: invocation.worker, text, signature })
}
