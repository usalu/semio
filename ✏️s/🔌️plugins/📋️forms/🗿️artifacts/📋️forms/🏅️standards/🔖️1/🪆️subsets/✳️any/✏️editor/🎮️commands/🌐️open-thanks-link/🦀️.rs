//! 🌐️ Asks the host to open the address the thank-you page links to.
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::schema::definition::is_thanks_link;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "open-thanks-link")]
pub struct OpenThanksLink {}

pub fn handle(_payload: &OpenThanksLink, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let address = doc.snapshot.definition.thanks.as_ref().and_then(|thanks| thanks.link_url.as_deref()).filter(|address| is_thanks_link(address));
    let url = address.ok_or_else(|| Fault::from("forms-thanks-link-missing"))?.to_owned();
    Ok(Emit::effect(Effect::OpenExternalUrl { url }))
}
