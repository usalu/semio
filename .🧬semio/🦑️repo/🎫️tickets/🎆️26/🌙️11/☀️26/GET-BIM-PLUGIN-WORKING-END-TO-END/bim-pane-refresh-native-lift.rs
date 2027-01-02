const MAX_PANE_COUNTER: u64 = 9_007_199_254_740_991;
const MAX_PANE_ID_BYTES: usize = 256;
const MAX_PANE_BODY_KEY_BYTES: usize = 1_024;
const MAX_PANE_VIEW_BYTES: usize = 1_242_240;

fn pane_counter(value: &DslValue, key: &str) -> Lift<u64> {
    let n = word64(value, key)?;
    if !(1..=MAX_PANE_COUNTER).contains(&n) {
        return Err(outside());
    }
    Ok(n)
}

fn pane_text<'a>(value: &'a DslValue, key: &str, maximum: usize) -> Lift<&'a str> {
    let value = field(value, key)?.as_str().ok_or_else(outside)?;
    if value.is_empty() || value.len() > maximum || value.bytes().any(|byte| byte < 32 || byte == 127) {
        return Err(outside());
    }
    Ok(value)
}

fn pane_view(value: &DslValue) -> Lift<Vec<u8>> {
    let length = match value {
        DslValue::Bytes(bytes) => bytes.len(),
        other => other.as_array().ok_or_else(outside)?.len(),
    };
    if length > MAX_PANE_VIEW_BYTES {
        return Err(outside());
    }
    let mut owned = Vec::new();
    owned.try_reserve_exact(length).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "pane view allocation failed"))?;
    match value {
        DslValue::Bytes(bytes) => owned.extend_from_slice(bytes),
        other => {
            for byte in other.as_array().ok_or_else(outside)? {
                owned.push(byte.as_u64().and_then(|byte| u8::try_from(byte).ok()).ok_or_else(outside)?);
            }
        }
    }
    Ok(owned)
}

/// 🎟️ Lifts only one dedicated pane refresh with its bounded, exact surface context.
fn pane_refresh(value: &DslValue) -> Lift<ev::PaneRefreshEvent> {
    closed_natural_fields(value, &["request", "window"])?;
    let request = field(value, "request")?;
    let window = field(value, "window")?;
    closed_natural_fields(request, &["lifetime", "transitionSequence", "paneEpoch", "refreshId", "windowId", "windowKindId"])?;
    closed_natural_fields(window, &["surface", "bodyKey", "viewState"])?;
    let raw_lifetime = field(request, "lifetime")?;
    let raw_surface = field(window, "surface")?;
    closed_natural_fields(raw_lifetime, &["activationGeneration", "instanceId", "guestLifetime"])?;
    closed_natural_fields(raw_surface, &["instance", "surface"])?;
    let lifetime = lifetime(raw_lifetime)?;
    let transition_sequence = pane_counter(request, "transitionSequence")?;
    let pane_epoch = pane_counter(request, "paneEpoch")?;
    let refresh_id = pane_counter(request, "refreshId")?;
    let window_id = pane_text(request, "windowId", MAX_PANE_ID_BYTES)?;
    let window_kind_id = pane_text(request, "windowKindId", MAX_PANE_ID_BYTES)?;
    let surface = pane_text(raw_surface, "surface", MAX_PANE_ID_BYTES)?;
    let instance = word32(raw_surface, "instance")?;
    let body_key = pane_text(window, "bodyKey", MAX_PANE_BODY_KEY_BYTES)?;
    if lifetime.activation_generation == 0 || lifetime.guest_lifetime == 0 ||
        transition_sequence != pane_epoch || lifetime.instance_id != instance || window_id != surface {
        return Err(outside());
    }
    let view_state = pane_view(field(window, "viewState")?)?;
    Ok(ev::PaneRefreshEvent {
        request: pane_proof::PaneRefreshRequest {
            lifetime, transition_sequence, pane_epoch, refresh_id,
            window_id: window_id.to_owned(), window_kind_id: window_kind_id.to_owned(),
        },
        window: ev::SurfaceVisibleEvent {
            surface: ui::SurfaceRef { instance, surface: surface.to_owned() },
            body_key: body_key.to_owned(), view_state,
        },
    })
}

#[cfg(test)]
mod pane_refresh_tests {
    use super::*;
    use serde_json::{json, Value};

    fn event() -> Value {
        json!({
            "tag":"pane-refresh",
            "val":{
                "request":{"lifetime":{"activationGeneration":u64::MAX,"instanceId":3,"guestLifetime":7},
                    "transitionSequence":3,"paneEpoch":3,"refreshId":9,"windowId":"plan","windowKindId":"plan"},
                "window":{"surface":{"instance":3,"surface":"plan"},"bodyKey":"plan","viewState":[1,2,3]}
            }
        })
    }

    #[test]
    fn exact_pane_refresh_preserves_lifetime_scope_and_view() {
        let wire = event();
        let event = event_from_value(&DslValue::from(&wire)).unwrap();
        let ev::Event::PaneRefresh(event) = event else { panic!("typed pane refresh expected"); };
        assert_eq!(event.request.lifetime.activation_generation, u64::MAX);
        assert_eq!(event.request.refresh_id, 9);
        assert_eq!(event.request.pane_epoch, 3);
        assert_eq!(event.window.surface.surface, "plan");
        assert_eq!(event.window.view_state, vec![1, 2, 3]);
    }

    #[test]
    fn foreign_window_and_oversized_or_open_records_are_refused() {
        for (path, replacement) in [
            ("/val/request/refreshId", json!(0)),
            ("/val/request/paneEpoch", json!(1)),
            ("/val/window/surface/instance", json!(4)),
            ("/val/window/surface/surface", json!("foreign")),
            ("/val/request/windowId", json!("p".repeat(MAX_PANE_ID_BYTES + 1))),
            ("/val/window/bodyKey", json!("x\n")),
            ("/val/window/viewState", json!([256])),
        ] {
            let mut wire = event();
            *wire.pointer_mut(path).unwrap() = replacement;
            assert!(event_from_value(&DslValue::from(&wire)).is_err(), "{path}");
        }
        let mut wire = event();
        wire["val"]["window"]["surface"]["extra"] = json!(true);
        assert!(event_from_value(&DslValue::from(&wire)).is_err());
    }
}
