//! 📦️ Closed refusal when this authenticated socket has no admitted original Source.

use protocol::original::{Client, ErrorCode, Server};
use super::{member_query, original_upload, HubState, SocketLiveLeaseV1};

pub(super) fn unavailable(message: Client) -> Server {
    match message {
        Client::Open { request_id, .. } => Server::Error { request_id, code: ErrorCode::Unavailable },
        Client::Read { request_id, .. } | Client::Cancel { request_id } => Server::Error { request_id, code: ErrorCode::InvalidRequest },
    }
}

/// 🔐️ Checks the live socket's exact parent frontier before refusing an unmounted source.
pub(super) async fn admit<'a>(state: &'a HubState, live: &'a SocketLiveLeaseV1, handle: &'a db::ArtifactHandle, message: Client) -> (Server, Option<member_query::MemberQueryFrontierGuard<'a>>) {
    let guard = match &message {
        Client::Open { frontier, .. } => {
            let expected = original_upload::expected(frontier.clone());
            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
            member_query::MemberQueryFrontierGuard::acquire_capture(state, live, handle, &expected, deadline).await
        }
        _ => None,
    };
    (unavailable(message), guard)
}

#[cfg(test)]
mod tests {
    #[test]
    fn current_original_wire_refuses_without_an_owned_source() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️wire-refusal.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let request = protocol::original::decode_client(&row["client"].to_string()).unwrap();
            let response = super::unavailable(request);
            let text = protocol::original::encode_server(&response).unwrap();
            let independent: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(independent, row["server"]);
            assert!(protocol::original::decode_upload_client(&row["client"].to_string()).is_none());
        }
        for row in fixture["invalid"].as_array().unwrap() {
            assert!(protocol::original::decode_client(&row.to_string()).is_none());
        }
        let gates: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔐️gate.json")).unwrap();
        for row in gates.as_array().unwrap() {
            let request = protocol::original::decode_client(&fixture["cases"][row["case"].as_u64().unwrap() as usize]["client"].to_string()).unwrap();
            let response = protocol::original::encode_server(&super::unavailable(request)).unwrap();
            let response: serde_json::Value = serde_json::from_str(&response).unwrap();
            assert_eq!(response["OriginalError"]["code"], row["code"]);
        }
    }
}
