//! 📝️ Enforces generation text and ordering rules shared with repository graph writers.

use super::{HeadError, JsonValue, POLICY};

pub(super) fn bounded(text: &str, maximum: usize) -> Result<(), HeadError> {
    if text.len() <= maximum || text.encode_utf16().count() <= maximum {
        Ok(())
    } else {
        Err(HeadError::Corrupt)
    }
}

fn fields(row: &JsonValue, keys: &[&str], maximum: usize) -> Result<(), HeadError> {
    for key in keys {
        if let Some(text) = row[*key].as_str() {
            bounded(text, maximum)?;
        }
    }
    Ok(())
}

pub(super) fn manifest(value: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<(), HeadError> {
    let maximum = POLICY.text_maximum;
    if let Some(inventories)=value["assembly"]["inventories"].as_array() {
        let mut previous=None;
        for row in inventories {
            if cancelled() { return Err(HeadError::Cancelled); }
            let key=row["namespace"].as_str().zip(row["digest"].as_str()).ok_or(HeadError::Corrupt)?;
            if previous.is_some_and(|prior|prior>=key) { return Err(HeadError::Corrupt); }
            previous=Some(key);
        }
    }
    for (name, owner) in value["owners"].as_object().ok_or(HeadError::Corrupt)?.iter() {
        if cancelled() { return Err(HeadError::Cancelled); }
        if name.is_empty() { return Err(HeadError::Corrupt); }
        bounded(name, maximum)?;
        fields(owner, &["root", "config", "nativeRoot"], maximum)?;
        fields(owner, &["tag"], POLICY.tag_maximum)?;
        if let Some(reads) = owner["reads"].as_object() {
            for (_, list) in reads.iter() {
                let Some(values) = list.as_array() else { continue; };
                let mut previous = None;
                for (index, item) in values.iter().enumerate() {
                    if index % 256 == 0 && cancelled() { return Err(HeadError::Cancelled); }
                    let text = item.as_str().ok_or(HeadError::Corrupt)?;
                    bounded(text, maximum)?;
                    if previous.is_some_and(|prior| prior >= text) { return Err(HeadError::Corrupt); }
                    previous = Some(text);
                }
            }
        }
    }
    if let Some(notices) = value["catalogueUnavailable"].as_array() {
        for notice in notices {
            if cancelled() { return Err(HeadError::Cancelled); }
            fields(notice, &["root", "source", "project", "reason"], maximum)?;
            if let Some(missing) = notice["missing"].as_array() {
                for (index, item) in missing.iter().enumerate() {
                    if index % 256 == 0 && cancelled() { return Err(HeadError::Cancelled); }
                    bounded(item.as_str().ok_or(HeadError::Corrupt)?, maximum)?;
                }
            }
        }
    }
    Ok(())
}
