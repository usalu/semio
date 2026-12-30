//! 🌧️ A portable weather selection retains its exact source and link as one authority.

use semio_framework_value::{paged::PagedUtf8, shared_issuance::SealedShared};

/// 📏 Maximum canonical EPW source size in UTF-8 bytes.
pub const MAXIMUM_WEATHER_SOURCE_BYTES: usize = 8 * 1024 * 1024;

/// 🌦️ The selected weather identity and its canonical EPW text.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "portable-weather")]
#[value(rename_all = "camelCase")]
pub struct PortableWeather {
    pub link: store::ArtifactLink,
    pub source: PagedUtf8<MAXIMUM_WEATHER_SOURCE_BYTES>,
}

/// 🔐 One sealed authority makes source and link replaceable together.
pub type SealedPortableWeather = SealedShared<PortableWeather>;

impl PortableWeather {
    /// 🔗️ The captured text belongs only to its exact selected pinned weather identity.
    pub fn selected_by(&self, selected: Option<&store::ArtifactLink>) -> bool {
        self.is_capture_eligible() && selected == Some(&self.link)
    }

    /// 📌 Whether the selection can be published as a portable capture.
    pub fn is_capture_eligible(&self) -> bool {
        let dialect = &self.link.target.dialect;
        let pinned = match &self.link.pin {
            store::LinkPin::Checkpoint { id } => !id.is_empty(),
            store::LinkPin::Snapshot { blob } => !blob.hash.is_empty() && !blob.media_type.is_empty(),
            store::LinkPin::Head => false,
        };
        !self.link.target.artifact_id.is_empty()
            && self.link.role == "weather"
            && dialect.artifact_kind == "s.stdio.epw"
            && dialect.standard == "energyplus"
            && dialect.subset == "*"
            && pinned
    }
}
