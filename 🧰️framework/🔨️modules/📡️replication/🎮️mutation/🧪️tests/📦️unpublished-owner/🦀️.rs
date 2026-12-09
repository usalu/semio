//! 📦️ Subject adapter of the unpublished-owner case: the central applier of the mutation crate answers every committed prepared field case on an unpublished owner and on a cold scratch projection, in the projection shapes of the SQLite oracle in `🟦️.ts`.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter, whose projections these are
//! @see ../../🔺️diff/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_replication_mutation::{apply_diff_cold, apply_diff_cold_into, ApplyCapability, ColdDiffAlgebra, ColdMutationDiff, DiffAlgebra, MutationApplyError, MutationApplyResult, MutationDiff, PreparedField};
    use semio_framework_value as _;
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::cell::Cell;

    const CORPUS: &str = "shared://📦️prepared-fields/🔣️.json";

    thread_local! {
        static CLONES: Cell<usize> = const { Cell::new(0) };
        static PROJECTION_RETIREMENTS: Cell<usize> = const { Cell::new(0) };
        static FIELD_RETIREMENTS: Cell<usize> = const { Cell::new(0) };
    }

    #[derive(Debug, PartialEq)]
    struct Projection {
        first: i64,
        second: i64,
    }

    impl Clone for Projection {
        fn clone(&self) -> Self {
            CLONES.with(|value| value.set(value.get() + 1));
            Self { first: self.first, second: self.second }
        }
    }

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
    #[value(rename_all = "camelCase", default)]
    struct Diff {
        first: Option<i64>,
        second: Option<i64>,
        refuse: bool,
    }

    fn retire_field(_: i64) {
        FIELD_RETIREMENTS.with(|value| value.set(value.get() + 1));
    }

    fn refusal() -> MutationApplyError {
        MutationApplyError { code: "mutation.apply.refused".into(), message: "later field refused".into(), target: vec!["second".into()] }
    }

    impl DiffAlgebra<Projection> for Diff {
        fn is_empty(&self) -> bool {
            self.first.is_none() && self.second.is_none()
        }
    }

    impl ColdDiffAlgebra<Projection> for Diff {
        fn inverse(&self, base: &Projection) -> Self {
            Self { first: self.first.map(|_| base.first), second: self.second.map(|_| base.second), refuse: false }
        }
    }

    impl ColdMutationDiff<Projection> for Diff {
        fn absorb(&mut self, other: Self) {
            self.first = other.first.or(self.first);
            self.second = other.second.or(self.second);
            self.refuse |= other.refuse;
        }

        fn apply(&self, unpublished: &mut Projection, capability: ApplyCapability) -> MutationApplyResult<()> {
            let first = self.first.map(|value| PreparedField::prepare(&unpublished.first, retire_field, capability, |candidate| { *candidate = value; Ok(()) })).transpose()?;
            let second = self
                .second
                .map(|value| {
                    PreparedField::prepare(&unpublished.second, retire_field, capability, |candidate| {
                        if self.refuse {
                            return Err(refusal());
                        }
                        *candidate = value;
                        Ok(())
                    })
                })
                .transpose()?;
            if self.refuse && self.second.is_none() {
                return Err(refusal());
            }
            if let Some(first) = first {
                first.install(&mut unpublished.first);
            }
            if let Some(second) = second {
                second.install(&mut unpublished.second);
            }
            Ok(())
        }
    }

    impl MutationDiff<Projection> for Diff {
        fn retire_projection(_: Projection) {
            PROJECTION_RETIREMENTS.with(|value| value.set(value.get() + 1));
        }
    }

    fn number(value: &Json, key: &str) -> Result<i64, String> {
        match value.get(key) {
            Some(Json::Number(found)) => Ok(*found as i64),
            _ => Err(format!("{CORPUS} carries no number {key}")),
        }
    }

    fn optional(value: &Json, key: &str) -> Option<i64> {
        match value.get(key) {
            Some(Json::Number(found)) => Some(*found as i64),
            _ => None,
        }
    }

    fn object(entries: Vec<(&str, Json)>) -> Json {
        Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn count(cell: &'static std::thread::LocalKey<Cell<usize>>) -> Json {
        Json::Number(cell.with(Cell::get) as f64)
    }

    fn fields(projection: &Projection) -> Json {
        object(vec![("first", Json::Number(projection.first as f64)), ("second", Json::Number(projection.second as f64))])
    }

    fn reset() {
        for cell in [&CLONES, &PROJECTION_RETIREMENTS, &FIELD_RETIREMENTS] {
            cell.with(|value| value.set(0));
        }
    }

    fn cases(ctx: &Context<'_>) -> Result<(Projection, Vec<(String, Diff)>), String> {
        let document = ctx.input_json(CORPUS)?;
        let base = document.get("base").ok_or_else(|| format!("{CORPUS} carries no base"))?;
        let projection = Projection { first: number(base, "first")?, second: number(base, "second")? };
        let rows = document
            .array("cases")
            .iter()
            .map(|row| {
                let diff = row.get("diff").ok_or_else(|| format!("{CORPUS} carries a case without a diff"))?;
                let refuse = matches!(diff.get("refuse"), Some(Json::Bool(true)));
                Ok((row.str("id"), Diff { first: optional(diff, "first"), second: optional(diff, "second"), refuse }))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok((projection, rows))
    }

    pub fn owner_apply(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (base, rows) = cases(ctx)?;
        let projected = rows
            .into_iter()
            .map(|(id, diff)| {
                reset();
                let mut owner = Projection { first: base.first, second: base.second };
                let refused = apply_diff_cold_into(&diff, &mut owner).is_err();
                object(vec![("id", Json::String(id)), ("refused", Json::Bool(refused)), ("first", Json::Number(owner.first as f64)), ("second", Json::Number(owner.second as f64)), ("projectionClones", count(&CLONES)), ("fieldRetirements", count(&FIELD_RETIREMENTS))])
            })
            .collect();
        Ok(Outcome::projection(Json::Array(projected)))
    }

    pub fn cold_apply(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (base, rows) = cases(ctx)?;
        let projected = rows
            .into_iter()
            .map(|(id, diff)| {
                reset();
                let original = Projection { first: base.first, second: base.second };
                let applied = apply_diff_cold(&diff, &original);
                object(vec![
                    ("id", Json::String(id)),
                    ("refused", Json::Bool(applied.is_err())),
                    ("original", fields(&original)),
                    ("applied", applied.as_ref().map_or(Json::Null, fields)),
                    ("projectionClones", count(&CLONES)),
                    ("projectionRetirements", count(&PROJECTION_RETIREMENTS)),
                    ("fieldRetirements", count(&FIELD_RETIREMENTS)),
                ])
            })
            .collect();
        Ok(Outcome::projection(Json::Array(projected)))
    }
}

/// 🧪️ Subject role only — the oracle is SQLite in `🟦️.ts`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("owner-apply", subject::owner_apply).subject("cold-apply", subject::cold_apply);
    built
}
