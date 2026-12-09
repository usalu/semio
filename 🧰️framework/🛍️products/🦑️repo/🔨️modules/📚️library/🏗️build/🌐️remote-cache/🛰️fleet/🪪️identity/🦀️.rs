//! 🪪️ The identity of a machine of the fleet as a client: the Ed25519 key of each role, the string every request signs and the headers that carry the signature. No external library: the hashes and the curve are written here and checked against the vectors the TypeScript signer (`node:crypto`) produced.
//!
//! @see ./🟦️.ts the TypeScript twin and oracle, ./🧬️schema/🔣️.json the registration

#[path = "🔐️primitives/🦀️.rs"]
pub mod primitives;

#[path = "🔏️signer/🦀️.rs"]
pub mod signer;

#[path = "📇️registration/🦀️.rs"]
pub mod registration;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
