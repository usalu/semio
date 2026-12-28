//! 📇️ Authenticated, space-scoped discovery of the current native roster.

use axum::extract::{OriginalUri, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use semio_hub_directory::AuthSessionDirectory;
use semio_hub_directory_contract::model::SocketSessionBindingStatus;
use semio_hub_ledgers::socket_grants::{SocketBindingGuardV1, SocketBindingKeyV1};
use semio_hub_route_models::directory_commands::AuthedUser;
use semio_hub_auth::rate_limit::{RateLimitSubjectV1, StreamLimitClassV1};
use semio_hub_runtime::transport::rate_limit_refusal_response;
use semio_hub_route_models::artifact_creation::artifact_creation_space_id_v1;
use semio_hub_runtime::support::now_ms;
use semio_hub_session_routes::directory_commands::resolve_optional_bearer_user;
use semio_hub_state::HubState;

async fn caller(state: &HubState, headers: &HeaderMap) -> Result<AuthedUser, StatusCode> {
    match tokio::time::timeout(std::time::Duration::from_secs(2), resolve_optional_bearer_user(state, headers)).await {
        Ok(Ok(Some(caller))) => Ok(caller),
        Ok(Ok(None)) => Err(StatusCode::UNAUTHORIZED),
        Ok(Err(status)) => Err(status),
        Err(_) => Err(StatusCode::SERVICE_UNAVAILABLE),
    }
}

async fn membership(state: &HubState, caller: &AuthedUser, space_id: &str) -> Result<Vec<SocketBindingGuardV1>, StatusCode> {
    let guards = tokio::time::timeout(std::time::Duration::from_secs(2), state.socket_binding_gates.share_bindings(vec![
        SocketBindingKeyV1::User(caller.user_id.clone()),
        SocketBindingKeyV1::Session(caller.session_id.clone()),
        SocketBindingKeyV1::DirectorySpaceAuthority { space_id: space_id.to_string() },
        SocketBindingKeyV1::Membership { user_id: caller.user_id.clone(), space_id: space_id.to_string() },
    ])).await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    match tokio::time::timeout(std::time::Duration::from_secs(2), state.directory.socket_session_binding(&caller.session_id, &caller.user_id, caller.authorization_generation, Some(space_id), now_ms())).await {
        Ok(Ok(SocketSessionBindingStatus::Active { role: Some(_), .. })) => Ok(guards),
        Ok(Ok(SocketSessionBindingStatus::Active { .. } | SocketSessionBindingStatus::MembershipLost)) => Err(StatusCode::FORBIDDEN),
        Ok(Ok(SocketSessionBindingStatus::Revoked | SocketSessionBindingStatus::Expired)) => Err(StatusCode::UNAUTHORIZED),
        Ok(Ok(SocketSessionBindingStatus::Unavailable)) | Ok(Err(_)) | Err(_) => Err(StatusCode::SERVICE_UNAVAILABLE),
    }
}

/// 🔐️ Returns one current native roster to a current member; it grants no artifact access or installation.
pub async fn get_space_native_roster(Path(space_id): Path<String>, OriginalUri(uri): OriginalUri, headers: HeaderMap, State(state): State<HubState>) -> Response {
    if uri.query().is_some() || !artifact_creation_space_id_v1(&space_id) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let caller = match caller(&state, &headers).await { Ok(caller) => caller, Err(status) => return status.into_response() };
    let _guards = match membership(&state, &caller, &space_id).await { Ok(guards) => guards, Err(status) => return status.into_response() };
    let state = state.capture_current_catalog();
    let Some(_current) = state.catalog_current.retain(state.catalog_generation()).await else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let Some(catalog) = state.catalog_generation().verified_catalog.as_ref() else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let Ok(roster) = serde_json::from_slice::<serde_json::Value>(&catalog.native_roster_json()) else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
    let Ok(body) = serde_json::to_vec(&serde_json::json!({ "schema": "semio.hub.space-native-roster/v1", "spaceId": space_id, "roster": roster })) else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
    if body.len() > 4 * 1024 * 1024 { return StatusCode::SERVICE_UNAVAILABLE.into_response(); }
    (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "application/json"), (axum::http::header::CACHE_CONTROL, "no-store")], body).into_response()
}

/// 📦️ Streams an exact verified native artifact only while its roster and space authority remain current.
pub async fn get_space_native_artifact(Path((space_id, roster_identity, plugin_id, asset)): Path<(String, String, String, String)>, OriginalUri(uri): OriginalUri, headers: HeaderMap, State(state): State<HubState>) -> Response {
    if uri.query().is_some() || !artifact_creation_space_id_v1(&space_id) || roster_identity.len() != 64 || !roster_identity.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) || plugin_id.is_empty() || plugin_id.len() > 256 || !matches!(asset.as_str(), "component" | "descriptor" | "receipt") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let caller = match caller(&state, &headers).await { Ok(caller) => caller, Err(status) => return status.into_response() };
    let guards = match membership(&state, &caller, &space_id).await { Ok(guards) => guards, Err(status) => return status.into_response() };
    let state = state.capture_current_catalog();
    let generation = state.catalog_generation().clone();
    let Some(current) = state.catalog_current.retain(&generation).await else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let Some(catalog) = generation.verified_catalog.as_ref() else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let Ok(roster) = serde_json::from_slice::<serde_json::Value>(&catalog.native_roster_json()) else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
    if roster["identity"].as_str() != Some(roster_identity.as_str()) { return StatusCode::CONFLICT.into_response(); }
    let Some(package) = catalog.packages().iter().find(|p| p.plugin_id == plugin_id) else { return StatusCode::NOT_FOUND.into_response() };
    if asset != "component" {
        let bytes = if asset == "descriptor" { package.descriptor_bytes().to_vec() } else { package.receipt().encode_canonical() };
        return (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "application/octet-stream".to_string()), (axum::http::header::CONTENT_LENGTH, bytes.len().to_string()), (axum::http::header::CACHE_CONTROL, "no-store".to_string())], bytes).into_response();
    }
    let permit = match state.asset_streams.admit(StreamLimitClassV1::ExecutionTargetAsset, RateLimitSubjectV1::principal(&caller.session_id)).await {
        Ok(permit) => permit,
        Err(refusal) => return rate_limit_refusal_response(refusal),
    };
    let Ok(stream) = package.component().stream() else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let length = stream.byte_length();
    drop(current);
    drop(guards);
    let body = axum::body::Body::from_stream(futures::stream::unfold(Some((stream, permit, state, caller, space_id, generation)), |slot| async move {
        let (mut stream, permit, state, caller, space_id, generation) = slot?;
        let guards = match membership(&state, &caller, &space_id).await {
            Ok(guards) => guards,
            Err(_) => return Some((Err(std::io::Error::other("native artifact membership changed")), None)),
        };
        let Some(current) = state.catalog_current.retain(&generation).await else {
            return Some((Err(std::io::Error::other("native artifact catalogue changed")), None));
        };
        let chunk = stream.next_chunk().await;
        drop(current);
        drop(guards);
        chunk.map(|chunk| (chunk.map_err(|error| std::io::Error::other(error.to_string())), Some((stream, permit, state, caller, space_id, generation))))
    }));
    (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "application/octet-stream".to_string()), (axum::http::header::CONTENT_LENGTH, length.to_string()), (axum::http::header::CACHE_CONTROL, "no-store".to_string())], body).into_response()
}
