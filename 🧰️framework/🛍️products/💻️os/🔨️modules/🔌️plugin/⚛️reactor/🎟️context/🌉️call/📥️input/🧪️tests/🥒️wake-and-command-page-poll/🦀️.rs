//! ⚛️ Subject adapter of the inline Poll decoders: the Wake and command-page decoders of `semio-plugin-actor-input-wire` decode every fixture row of the case under a metered original turn, and the adapter projects what they built and what they spent.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter: Python's `re` and `json`

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_job::{Generation, OperationId, OriginalTurnFailure, StepContext};
    use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value::{RetainedCloneGrant, ValueError};
    use semio_plugin_abi::owned_abi::{ActorInput, OwnedCorePollLimits};
    use semio_plugin_actor_input_wire::{command_page_poll, wake_poll};
    use semio_repo_test_host::{Context, Json, Outcome};

    const WAKE: &str = "shared://🥒️wake-and-command-page-poll/🧫️wake-poll.json";
    const PAGE: &str = "shared://🥒️wake-and-command-page-poll/🧫️command-page-poll.json";
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };

    type Advance = fn(&[u8], &mut Option<u64>, &mut Option<ActorInput>, &mut StepContext<'_>) -> Result<Option<Result<(), ValueError>>, OriginalTurnFailure>;

    /// 🔢️ A decimal as JSON.
    fn number(value: impl Into<f64>) -> Json {
        Json::Number(value.into())
    }

    /// 📏️ The eleven limits a decoded Poll carries.
    fn limits(found: &OwnedCorePollLimits) -> Json {
        Json::Array((0..OwnedCorePollLimits::ARITY).map(|index| Json::Number(found.scalar_at(index).unwrap_or_default() as f64)).collect())
    }

    /// 🧾️ What one decoded Poll carries, in the shape the oracle projects.
    fn carried(input: &ActorInput) -> Vec<(String, Json)> {
        let ActorInput::Poll(poll) = input else { return vec![("events".into(), Json::Null), ("limits".into(), Json::Null), ("cursor".into(), Json::Null), ("page".into(), Json::Null)] };
        let (cursor, page) = match &poll.command_page {
            Some((cursor, page)) => (
                Json::Object(vec![
                    ("owner".into(), number(cursor.owner as f64)),
                    ("generation".into(), number(cursor.generation as f64)),
                    ("commandIndex".into(), number(cursor.command_index)),
                    ("commandCount".into(), number(cursor.command_count)),
                    ("instance".into(), number(cursor.instance)),
                    ("seq".into(), number(cursor.seq as f64)),
                    ("kind".into(), number(cursor.kind)),
                    ("pageIndex".into(), number(cursor.page_index)),
                    ("pageCount".into(), number(cursor.page_count)),
                    ("itemCount".into(), number(cursor.item_count)),
                    ("metadata".into(), number(cursor.metadata)),
                ]),
                Json::Array(page.as_slice().iter().map(|byte| number(*byte)).collect()),
            ),
            None => (Json::Null, Json::Null),
        };
        vec![("events".into(), number(poll.events.len() as f64)), ("limits".into(), limits(&poll.limits)), ("cursor".into(), cursor), ("page".into(), page)]
    }

    /// 🎟️ One row offered to a decoder under its own metered turn: what it built, the work it spent, and the retirement of what it built.
    fn offered(advance: Advance, wire: &[u8], name: &str) -> Result<(bool, Vec<(String, Json)>, u128), String> {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(961), Generation(2), STOCK, || Some(1), 1_000_000, 100_000);
        caller.audit_heap();
        let mut selected = Some(u64::MAX);
        let mut input = None;
        let mut spent = 0;
        let mut accepted = false;
        caller
            .bare_turn(STOCK, |cx| {
                let before = cx.original_work_units_spent();
                accepted = matches!(advance(wire, &mut selected, &mut input, cx)?, Some(Ok(())));
                spent = cx.original_work_units_spent() - before;
                Ok(())
            })
            .map_err(|_| format!("{name}: the original turn failed"))?;
        let carried = input.as_ref().map(carried).unwrap_or_default();
        if let Some(built) = input.take() {
            let mut owner = ControlledRetirement::retain(built);
            for _ in 0..128 {
                if owner.terminal_is_empty() {
                    break;
                }
                caller.retirement_turn(STOCK, |cx| semio_plugin_abi::actor_input_receipt::retire_step(&mut owner, cx)).map_err(|_| format!("{name}: the retirement turn failed"))?;
            }
        }
        caller.retire(STOCK);
        Ok((accepted, carried, spent))
    }

    /// 📥️ The fixture rows of one document.
    fn rows(ctx: &Context<'_>, uri: &str) -> Result<Vec<Json>, String> {
        match ctx.input_json(uri)? {
            Json::Array(items) => Ok(items),
            _ => Err(format!("{uri} is not a list of rows")),
        }
    }

    /// 🗺️ The projection of every row of one document.
    fn decoded(ctx: &Context<'_>, uri: &str, advance: Advance) -> Result<Outcome, String> {
        let mut projected = Vec::new();
        for row in rows(ctx, uri)? {
            let name = row.str("name");
            let (accepted, carried, spent) = offered(advance, row.str("wire").as_bytes(), &name)?;
            let members = if accepted {
                let mut members = vec![("decoded".to_string(), Json::Bool(true))];
                members.extend(carried);
                members.push(("work".into(), number(spent as f64)));
                members
            } else {
                ["events", "limits", "cursor", "page", "work"].iter().map(|member| ((*member).to_string(), Json::Null)).chain(std::iter::once(("decoded".to_string(), Json::Bool(false)))).collect()
            };
            projected.push((name, Json::Object(members)));
        }
        Ok(Outcome::projection(Json::Object(projected)))
    }

    /// ⏰️ Every wake row.
    pub fn wake(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, WAKE, wake_poll::advance)
    }

    /// 📄️ Every command-page row.
    pub fn command_page(ctx: &Context<'_>) -> Result<Outcome, String> {
        decoded(ctx, PAGE, command_page_poll::advance)
    }

    /// 🚫️ Every non-canonical row of both documents, which the inline decoders must decline without leaving a partial input.
    pub fn declined(ctx: &Context<'_>) -> Result<Outcome, String> {
        let mut projected = Vec::new();
        for (prefix, uri, advance) in [("wake", WAKE, wake_poll::advance as Advance), ("page", PAGE, command_page_poll::advance as Advance)] {
            for row in rows(ctx, uri)?.into_iter().filter(|row| matches!(row.get("canonical"), Some(Json::Bool(false)))) {
                let name = row.str("name");
                let (accepted, carried, _) = offered(advance, row.str("wire").as_bytes(), &name)?;
                projected.push((format!("{prefix}:{name}"), Json::Object(vec![("declined".into(), Json::Bool(!accepted && carried.is_empty()))])));
            }
        }
        Ok(Outcome::projection(Json::Object(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is Python's `re` and `json` in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("canonical-wake-poll-is-decoded-inline", subject::wake)
        .subject("canonical-command-page-poll-is-decoded-inline", subject::command_page)
        .subject("non-canonical-wire-keeps-the-generic-decoder", subject::declined);
    built
}
