//! 🎫️ The shared URI, date scope, and keyset rules for repository ticket pages.

use super::{path_page, HandlerError, ResourceTemplate};
use serde_json::{json, Value};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🎫️ticket-page.json")).expect("ticket page schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }

fn bound(name: &str) -> usize { policy()[name].as_u64().unwrap() as usize }

/// 🗂️ Advertises the dated ticket page with the existing MCP resource-template mechanism.
pub fn template() -> ResourceTemplate {
    ResourceTemplate { uri_template: policy()["template"].as_str().unwrap().into(), name: "tickets-page".into(), title: String::new(),
        description: policy()["description"].as_str().unwrap().into(), mime_type: "application/json".into() }
}

/// 📏️ Bounds a page before its JSON text is embedded in the transport payload.
pub fn budget(payload_limit: usize) -> usize { bound("maximumBytes").min(payload_limit / 8) }

fn numeric(value: &str) -> Option<i64> {
    value.bytes().all(|character| character.is_ascii_digit()).then(|| value.parse().ok()).flatten()
}

fn civil_day(year: i64, month: i64, day: i64) -> bool {
    let month_days = match month { 2 => if year % 4 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
    (1..=12).contains(&month) && (1..=month_days).contains(&day)
}

/// 🔑️ The complete key of a listed ticket, using the authored two-digit year in storage.
pub struct TicketKey { pub year: i64, pub month: i64, pub day: i64, pub slug: String }

impl TicketKey {
    fn parse(path: &str) -> Option<Self> {
        let mut parts = path.splitn(4, '/');
        let (year, month, day, slug) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        if year.len() != 2 || month.len() != 2 || day.len() != 2 || !valid_slug(slug)
            || path.encode_utf16().count() > bound("maximumPathUnits") { return None; }
        let (year, month, day) = (numeric(year)?, numeric(month)?, numeric(day)?);
        if !civil_day(year, month, day) { return None; }
        Some(Self { year, month, day, slug: slug.into() })
    }

    /// 🧭️ Checks whether a stored date and slug can be repeated in a continuation.
    pub fn valid(&self) -> bool { Self::parse(&self.path()).is_some() }

    /// 🛤️ Formats the logical path used by ticket queries.
    pub fn path(&self) -> String { format!("{:02}/{:02}/{:02}/{}", self.year, self.month, self.day, self.slug) }
}

fn valid_slug(slug: &str) -> bool {
    slug.split('/').all(|segment| !segment.is_empty() && !segment.starts_with('.') && !segment.ends_with(['.', ' '])
        && !segment.contains(['\\', ':', '<', '>', '"', '|', '?', '*']) && !segment.chars().any(|character| character < '\u{20}' || character == '\u{7f}'))
}

/// 📄️ A validated request with a calendar prefix and optional resume key.
pub struct TicketPage {
    pub date: [Option<i64>; 3],
    pub after: Option<TicketKey>,
    pub limit: usize,
    date_text: String,
    scope: String,
}

/// 🎟️ The closed read model included in the live collection.
pub struct TicketItem { pub key: TicketKey, pub title: String, pub status: String, pub goal: String }

impl TicketPage {
    /// 📥️ Validates an expanded resource URI and scopes its keyset cursor to this repository and date.
    pub fn parse(uri: &str, root: &str) -> Result<Self, HandlerError> {
        let arguments = path_page::query_arguments(uri, &["year", "month", "day", "limit", "cursor"], "invalid ticket page query")?;
        if uri.split('?').next() != Some("repo://tickets/page") { return Err(path_page::invalid("invalid ticket collection")); }
        let invalid = || path_page::invalid("invalid ticket date");
        let until = |key| arguments.get(key).map(|value| {
            let number = numeric(value).ok_or_else(invalid)?;
            match (key, value.len(), number) {
                ("year", 2, 0..=99) => Ok(number),
                ("year", 4, 2000..=2099) => Ok(number - 2000),
                ("month" | "day", 1..=2, 1..=31) => Ok(number),
                _ => Err(invalid()),
            }
        }).transpose();
        let (year, month, day) = (until("year")?, until("month")?, until("day")?);
        if month.is_some_and(|month| year.is_none() || month > 12)
            || day.is_some_and(|day| !year.zip(month).is_some_and(|(year, month)| civil_day(year, month, day))) {
            return Err(invalid());
        }
        let date = [year, month, day];
        let date_text = [year.map(|year| format!("{:04}", year + 2000)), month.map(|month| format!("{month:02}")), day.map(|day| format!("{day:02}"))]
            .into_iter().flatten().collect::<Vec<_>>().join("/");
        let scope = path_page::cursor_scope(root, "tickets", &date_text);
        let limit = path_page::page_limit(arguments.get("limit"), bound("defaultLimit"), bound("maximumLimit"))?;
        let after = arguments.get("cursor").map(|cursor| {
            let bad = || path_page::invalid("invalid cursor");
            let path = path_page::read_cursor(&scope, cursor, bound("maximumPathUnits"))?;
            let key = TicketKey::parse(&path).ok_or_else(bad)?;
            if date.iter().zip([key.year, key.month, key.day]).any(|(expected, value)| expected.is_some_and(|expected| expected != value)) { return Err(bad()); }
            Ok(key)
        }).transpose()?;
        Ok(Self { date, after, limit, date_text, scope })
    }

    /// 📦️ Renders the largest page that fits the query limits and transport budget.
    pub fn render(&self, items: Vec<TicketItem>, budget: usize) -> Result<String, HandlerError> {
        let mut more = items.len() > self.limit;
        let mut document = json!({"version":1,"date":self.date_text,"items":items.into_iter().take(self.limit).map(|item| {
            json!({"path":item.key.path(),"slug":item.key.slug,"title":item.title,"status":item.status,"goal":item.goal})
        }).collect::<Vec<_>>()});
        loop {
            let too_large = || HandlerError::tool("ticket page exceeds payload limit");
            if more {
                let key = document["items"].as_array().and_then(|items| items.last()).and_then(|row| row["path"].as_str()).ok_or_else(too_large)?;
                document["nextCursor"] = json!(path_page::write_cursor(&self.scope, key));
            }
            let text = document.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
            if text.len() <= budget { return Ok(text); }
            if document["items"].as_array_mut().and_then(Vec::pop).is_none() { return Err(too_large()); }
            more = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_page_uses_shared_scope_and_error_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🎫️ticket-page.json")).unwrap();
        for row in fixture["invalid"].as_array().unwrap() {
            let uri = format!("repo://tickets/page?{}", row["query"].as_str().unwrap());
            assert_eq!(TicketPage::parse(&uri, "/fixture").err().unwrap().message, row["message"].as_str().unwrap());
        }
        for row in fixture["pages"].as_array().unwrap() {
            let query = row["query"].as_str().unwrap();
            let uri = format!("repo://tickets/page?{query}");
            let page = TicketPage::parse(&uri, "/fixture").unwrap();
            assert_eq!(page.date_text, row["date"].as_str().unwrap());
            if let Some(first) = row["paths"].as_array().unwrap().first().and_then(Value::as_str) {
                let delimiter = if query.is_empty() { "" } else { "&" };
                let cursor = path_page::write_cursor(&page.scope, first);
                let uri = format!("{uri}{delimiter}cursor={cursor}");
                assert_eq!(TicketPage::parse(&uri, "/fixture").unwrap().after.unwrap().path(), first);
                assert!(TicketPage::parse(&uri, "/other").is_err());
            }
        }
    }
}
