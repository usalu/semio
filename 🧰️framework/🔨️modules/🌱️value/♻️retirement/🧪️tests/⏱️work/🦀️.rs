//! ⏱️ Subject adapter of the fixture-work case: the native close-work policy and the retained clone grant admission answer the committed neutral limits, scenario for scenario and in the projection shapes of the SQLite oracle in `🟦️.ts`.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, whose projections these are
//! @see ../🔬️unit/⏱️work/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
#[path = "../🔬️unit/⏱️work/🦀️.rs"]
mod work;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_value_control_contract::{retained_clone_grant_admits, RetainedCloneGrant, RetirementDemand};
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::panic::{catch_unwind, set_hook, take_hook, AssertUnwindSafe};

    use super::work;

    const LIMITS: &str = "shared://⏱️work/🔣️.json";

    fn limits(ctx: &Context<'_>) -> Result<Json, String> {
        ctx.input_json(LIMITS)
    }

    fn number(value: &Json, key: &str) -> Result<usize, String> {
        match value.get(key) {
            Some(Json::Number(found)) => Ok(*found as usize),
            _ => Err(format!("{LIMITS} carries no number {key}")),
        }
    }

    fn quiet<T>(run: impl FnOnce() -> T) -> Option<T> {
        let previous = take_hook();
        set_hook(Box::new(|_| {}));
        let outcome = catch_unwind(AssertUnwindSafe(run)).ok();
        set_hook(previous);
        outcome
    }

    fn accepts(rows: usize, turns: usize, idle: usize) -> bool {
        quiet(|| {
            let mut policy = work::Work::for_rows(rows);
            for _ in 0..turns.saturating_sub(idle) {
                policy.observe(false);
            }
            for _ in 0..idle {
                policy.observe(true);
            }
        })
        .is_some()
    }

    fn maximum(rows: usize) -> Option<usize> {
        let mut policy = quiet(|| work::Work::for_rows(rows))?;
        let mut accepted = 0usize;
        quiet(AssertUnwindSafe(|| loop {
            policy.observe(false);
            accepted += 1;
        }));
        Some(accepted + 1)
    }

    fn object(entries: Vec<(&str, Json)>) -> Json {
        Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn count(value: usize) -> Json {
        Json::Number(value as f64)
    }

    pub fn turn_limits(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = limits(ctx)?;
        let rows = document.array("cases");
        let projected = rows
            .iter()
            .map(|row| {
                let (count_of_rows, turns, idle) = (number(row, "rows")?, number(row, "turns")?, number(row, "idle")?);
                Ok(object(vec![("rows", count(count_of_rows)), ("turns", count(turns)), ("idle", count(idle)), ("accepted", Json::Bool(accepts(count_of_rows, turns, idle)))]))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(Json::Array(projected)))
    }

    pub fn row_limits(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = limits(ctx)?;
        let projected = document
            .array("rowLimits")
            .iter()
            .map(|row| {
                let rows = number(row, "rows")?;
                Ok(object(vec![("rows", count(rows)), ("maximum", maximum(rows).map_or(Json::Null, count))]))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(Json::Array(projected)))
    }

    pub fn selected_close(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = limits(ctx)?;
        let projected = document
            .array("selectedClose")
            .iter()
            .map(|row| {
                let (copy, capacity, release, depth) = (number(row, "copyBytes")?, number(row, "capacityBytes")?, number(row, "releaseBytes")?, number(row, "depth")?);
                let demand = RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, release_bytes: release, depth };
                let exact = [1, copy, capacity, release, depth];
                let grants = std::iter::once(exact).chain((0..5).map(|axis| {
                    let mut reduced = exact;
                    reduced[axis] = 0;
                    reduced
                }));
                let admitted = grants
                    .map(|[items, copy_bytes, capacity_bytes, release_bytes, depth]| {
                        Json::Bool(retained_clone_grant_admits(RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: copy_bytes, maximum_capacity_bytes: capacity_bytes, maximum_release_bytes: release_bytes, maximum_depth: depth }, demand))
                    })
                    .collect();
                Ok(object(vec![("copyBytes", count(copy)), ("capacityBytes", count(capacity)), ("releaseBytes", count(release)), ("depth", count(depth)), ("admitted", Json::Array(admitted))]))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Outcome::projection(Json::Array(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is SQLite in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("turn-limits", subject::turn_limits).subject("row-limits", subject::row_limits).subject("selected-close", subject::selected_close);
    built
}
