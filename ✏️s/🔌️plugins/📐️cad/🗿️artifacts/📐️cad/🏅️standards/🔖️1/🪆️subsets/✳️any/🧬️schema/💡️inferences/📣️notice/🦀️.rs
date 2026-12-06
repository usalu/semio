//! 📣️ `notice` — the typed notice a commit carries besides success: the interaction `Emit` publishes it as the app event [`CAD_NOTICE_EVENT_KIND`], the UI resolves `code` to its en+de text (the registered fault notices of `✏️editor/📣️fault-notices`) and fills the `params`. Schema: `📣️notice/🔣️.json`; TypeScript twin: `CadNotice` in `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🔗️linked-edit/🟦️.ts`.

use crate::linked_edit::CadUnlinkWarning;
use semio_framework_value::DslValue;
use std::collections::BTreeMap;

/// 📣️ The app event kind a notice is published as.
pub const CAD_NOTICE_EVENT_KIND: &str = "cad.notice";

/// 📣️ A notice of a successful commit that the user should still hear about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadNotice {
    pub code: String,
    pub severity: &'static str,
    pub params: BTreeMap<String, String>,
}

impl CadNotice {
    /// 🧾️ The event payload: `{ code, severity, params }`, params in key order.
    pub fn payload(&self) -> DslValue {
        let params = self.params.iter().map(|(key, value)| (key.clone(), DslValue::String(value.clone()))).collect::<Vec<_>>();
        DslValue::object([("code".to_string(), DslValue::String(self.code.clone())), ("severity".to_string(), DslValue::String(self.severity.to_string())), ("params".to_string(), DslValue::object(params))])
    }
}

/// 📣️ The notice that `warning.model_id` is no longer linked to `warning.origin_model_id`.
pub fn cad_unlink_notice(warning: &CadUnlinkWarning) -> CadNotice {
    CadNotice { code: warning.code.to_string(), severity: "warning", params: BTreeMap::from([("origin".to_string(), warning.origin_model_id.clone()), ("model".to_string(), warning.model_id.clone())]) }
}
