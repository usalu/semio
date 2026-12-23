//! 📣️ Notices of operator outputs: the reserved `$notices` entry of a [`Dictionary`].

use super::*;
pub use semio_framework_diagnostic::notice::{ItemNotice, NOTICES_KEY, Notice, NoticeText, Noticed};
use semio_framework_diagnostic::notice::{notice_line, notices_value, read_notices};

/// 📥️ Every notice of `output`, in item order.
pub fn output_notices(output: &Dictionary) -> Vec<ItemNotice> {
    output.get(NOTICES_KEY).map(|value| read_notices(&value.to_value())).unwrap_or_default()
}

/// 🔤️ The notices of `output` as one line in `locale`.
pub fn output_notice_line(output: &Dictionary, locale: &str) -> Option<String> {
    notice_line(&output_notices(output), locale)
}

/// ➕️ `output` with `notices` after those it already has; unchanged when there are none to add.
pub fn with_notices(output: Dictionary, notices: &[Notice]) -> Dictionary {
    if notices.is_empty() {
        return output;
    }
    let mut all: Vec<Notice> = output_notices(&output).into_iter().map(|found| found.notice).collect();
    all.extend_from_slice(notices);
    let value = Value::from_value(notices_value(&all)).expect("notices are an object of texts");
    output.insert(NOTICES_KEY, value)
}

/// 🧽️ The channels of `output` alone.
pub fn without_notices(output: &Dictionary) -> Dictionary {
    let mut channels = ColdDictionaryBuilder::new();
    for (key, value) in output.iter().filter(|(key, _)| key.as_str() != NOTICES_KEY) {
        channels.insert(key.clone(), value.clone());
    }
    channels.finish()
}
