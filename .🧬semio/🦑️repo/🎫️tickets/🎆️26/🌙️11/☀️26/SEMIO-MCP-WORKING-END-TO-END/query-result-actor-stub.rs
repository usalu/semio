#[derive(Clone,Copy)] pub enum OriginalJobOutputState { Running, Done, Failed }
#[derive(Clone,Copy)] pub struct OriginalJobOutcome { pub job:u64, pub operation:u64, pub generation:u64, pub state:OriginalJobOutputState, pub byte_length:u64 }
