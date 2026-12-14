mod protocol { pub type MutationEnvelope = Vec<u8>; }
#[derive(Clone)]
pub struct SharedCommandEnvelopes(std::sync::Arc<Vec<protocol::MutationEnvelope>>);
impl SharedCommandEnvelopes {
    /// 📤️ Transfers unique rows or copies them if another owner is still active.
    pub fn into_vec(self) -> Vec<protocol::MutationEnvelope> {
        std::sync::Arc::try_unwrap(self.0).unwrap_or_else(|shared| shared.as_ref().clone())
    }
}

fn main() {
 let original = std::sync::Arc::new(vec![vec![1u8, 2, 3]]);
 let address = original.as_ptr();
 let socket = SharedCommandEnvelopes(std::sync::Arc::clone(&original));
 let other = socket.clone().into_vec();
 assert_ne!(other.as_ptr(), address);
 assert_eq!(other.as_slice(), original.as_slice());
 drop(original);
 let settled = socket.into_vec();
 assert_eq!(settled.as_ptr(), address);
 assert_eq!(settled, other);
 println!("actual extracted shared custody: pending copy and settled move passed");
}
