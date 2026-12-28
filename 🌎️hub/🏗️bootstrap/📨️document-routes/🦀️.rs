//! 📨️ Hub document routes: document sockets, directory events, check in, administration, artifact creation, inference and asset routes over `HubState`.

#[path = "../🎟️socket-grants/🔌️live/🦀️.rs"]
pub mod socket_grants;

#[path = "../📣️directory-events/🦀️.rs"]
pub mod directory_events;

#[path = "../🔌️document-socket/🦀️.rs"]
pub mod document_socket;

#[path = "../🫥️referenced-payload/🦀️.rs"]
pub mod referenced_payload;

#[path = "../📌️check-in/🦀️.rs"]
pub mod check_in;

pub use semio_hub_admin_routes as admin;

#[path = "../🌱️artifact-creation/📨️routes/🦀️.rs"]
pub mod artifact_creation;

#[path = "../💡️inference/🦀️.rs"]
pub mod inference;

#[path = "../📇️native-roster/🦀️.rs"]
pub mod native_roster;

#[path = "../🧩️assets/🦀️.rs"]
pub mod assets;



#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
