//! 🧩️ Receives the viewer's host-provided operator catalogue and invalidates its preview session.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_flow::FlowEvalSession;
use semio_plugin::Fault;

/// 🧩️ One page of the host's flow extension catalogue.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-contributions")]
#[value(rename_all = "camelCase")]
pub struct SetContributions {
    pub json: String,
    pub page: u64,
    pub page_count: u64,
}

/// 📥️ Installs the page once even if session invalidation must be retried.
pub fn register_once(registered: &mut bool, payload: &SetContributions) -> Result<(), Fault> {
    if !*registered {
        let page = u32::try_from(payload.page).map_err(|_| Fault::from("flow.contributions-page-address-invalid"))?;
        let page_count = u32::try_from(payload.page_count).map_err(|_| Fault::from("flow.contributions-page-address-invalid"))?;
        semio_os_flow::sync_host_flow_extension_contributions_page(page, page_count, &payload.json).map_err(Fault::from)?;
        *registered = true;
    }
    Ok(())
}

/// 🔄️ Invalidates stale preview results under the caller's retained allocation effect.
pub fn invalidate(session: &mut FlowEvalSession, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(bool, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> {
    session.invalidate_for_flow_extension_registry(semio_os_flow::flow_extension_registry_generation(), effect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_page_address_is_not_marked_registered() {
        let cases = semio_framework_pack_json::parse(include_str!("🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let page = cases.get("invalid").unwrap().as_array().unwrap().last().unwrap().get("page").unwrap().as_u64().unwrap();
        let mut registered = false;
        let payload = SetContributions { page, page_count: 1, ..Default::default() };
        assert!(register_once(&mut registered, &payload).is_err());
        assert!(!registered);
    }
}
