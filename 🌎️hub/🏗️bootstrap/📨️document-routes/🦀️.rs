//! 📨️ Hub document routes: document sockets, directory events, check in, administration, artifact creation, inference and asset routes over `HubState`.

#[path = "../🎟️socket-grants/🔌️live/🦀️.rs"]
pub mod socket_grants;

#[path = "../📣️directory-events/🦀️.rs"]
pub mod directory_events;

#[path = "../🔌️document-socket/🦀️.rs"]
pub mod document_socket;

#[path = "../📌️check-in/🦀️.rs"]
pub mod check_in;

#[path = "../🛠️admin/🦀️.rs"]
pub mod admin;

#[path = "../🌱️artifact-creation/📨️routes/🦀️.rs"]
pub mod artifact_creation;

#[path = "../💡️inference/🦀️.rs"]
pub mod inference;

#[path = "../🧩️assets/🦀️.rs"]
pub mod assets;

#[path = "../🪞️pair-blobs/📨️routes/🦀️.rs"]
pub mod pair_blobs;


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
