//! 📡️ Subject adapter of the sessions case: the link of the terminal dashboard schedules its reconnects with a doubling wait that stops at eight seconds and starts over after a success, and the label catalogue words every daemon error in English and German. Both are held to the committed vectors; a deviation is an error.
//!
//! @see ./🥒️.feature
//! @see ../../🖥️terminal/📡️sessions/🦀️.rs
//! @see ../../🖥️terminal/🌐️labels/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_labels::labels;
    use semio_framework_repo_dashboard_terminal_core::sessions::Link;
    use semio_framework_repo_dashboard_wire::ipc::ErrorCode;
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_locale::Locale;
    use std::time::{Duration, Instant};

    const BACKOFF: &str = "shared://📡️sessions/backoff.json";
    const ERRORS: &str = "shared://📡️sessions/errors.json";

    fn object(entries: Vec<(&str, Json)>) -> Json { Json::Object(entries.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

    fn whole(vectors: &Json, name: &str) -> Result<u64, String> {
        vectors.get(name).map(Json::to_string).and_then(|number| number.parse().ok()).ok_or_else(|| format!("{BACKOFF} has no {name}"))
    }

    /// ⏳️ Six failed attempts, one after another, and a success.
    pub fn backoff(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(BACKOFF)?;
        let mut link = Link::default();
        let now = Instant::now();
        let mut waits = Vec::new();
        for _ in 0..whole(&vectors, "failures")? {
            link.schedule_reconnect(true, now);
            waits.push(link.next_attempt() - now);
        }
        let monotone = waits.windows(2).all(|pair| pair[1] >= pair[0]);
        let (first, last) = (Duration::from_millis(whole(&vectors, "firstWaitMs")?), Duration::from_millis(whole(&vectors, "lastWaitMs")?));
        if !monotone || waits[0] != first || waits.last() != Some(&last) || waits.iter().any(|wait| *wait > last) { return Err(format!("the waits {waits:?} deviate from the committed {first:?} .. {last:?}")); }
        link.schedule_reconnect(false, now);
        if link.backoff() != Duration::from_millis(whole(&vectors, "afterSuccessMs")?) { return Err(format!("the wait after a success is {:?}", link.backoff())); }
        Ok(Outcome::projection(object(vec![("waitsMs", Json::Array(waits.iter().map(|wait| Json::Number(wait.as_millis() as f64)).collect())), ("afterSuccessMs", Json::Number(link.backoff().as_millis() as f64))])))
    }

    /// 🌐️ Every daemon error in both languages of the committed notices.
    pub fn errors(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(ERRORS)?;
        let Some(Json::Array(cases)) = vectors.get("cases") else { return Err(format!("{ERRORS} has no cases")) };
        let mut notices = Vec::new();
        for case in cases {
            let code = ErrorCode::ALL.iter().copied().find(|code| code.as_str() == case.str("code")).ok_or_else(|| format!("unknown error code {}", case.str("code")))?;
            for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
                let notice = labels(locale).error(Some(code), &case.str("message"));
                if notice != case.str(language) { return Err(format!("{} in {language}: {notice:?} deviates from {:?}", case.str("code"), case.str(language))); }
                notices.push(object(vec![("code", Json::String(case.str("code"))), ("language", Json::String(language.to_string())), ("notice", Json::String(notice))]));
            }
        }
        Ok(Outcome::projection(object(vec![("notices", Json::Array(notices))])))
    }
}

/// 🎯️ Subject role only — no library words these notices or schedules these reconnects.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("reconnect-backoff", subject::backoff).subject("daemon-errors-in-language", subject::errors);
    built
}
