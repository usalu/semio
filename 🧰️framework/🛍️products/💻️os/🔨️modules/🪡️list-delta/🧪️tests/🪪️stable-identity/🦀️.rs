//! 🪪️ Subject adapter of the stable-identity case: the `semio-os-list-delta` crate replaces whole rows by identity, patches nested lists by coordinates, restores the base through the inverse and composes patches, as the committed vectors state.
//!
//! The row types are declared with the crate's own macros, exactly as its consumers do; every projection is built from the host's JSON value so the reference can be compared member by member.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the python-jsonpatch reference whose projections these are
//! @see ../../🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_dsl_record as _;
    use semio_os_list_delta::__mutation_diff::{self as diff, ApplyCapability, ColdDiffAlgebra, ColdMutationDiff, DiffAlgebra, MutationApplyResult, MutationDiff};
    use semio_os_list_delta::__value_derive::{FromValue, ToValue};
    use semio_os_list_delta::{list_delta, row_patch, ApplyError, Keyed, Parts, RowPatch};
    use semio_repo_test_host::{Context, Json, Outcome};

    const IDENTITY: &str = "shared://🪪️stable-identity/🔣️.json";
    const NESTED: &str = "shared://🪆️nested-inverse/🔣️.json";

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_os_list_delta::__dsl_record_derive::DslRecord)]
    #[value(rename_all = "camelCase")]
    struct Part {
        id: String,
        weight: i64,
    }

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_os_list_delta::__dsl_record_derive::DslRecord)]
    #[value(rename_all = "camelCase")]
    struct Item {
        id: String,
        value: i64,
        label: String,
        parts: Vec<Part>,
    }

    row_patch! { PartPatch of Part { set { weight: i64 } } }
    list_delta! { PartDelta { removal: PartRemoval, insertion: PartInsertion, relocation: PartRelocation, modification: PartModification, row: Part, patch: PartPatch, key: id } }
    row_patch! { ItemPatch of Item { set { value: i64 } nest { parts: PartDelta } set { label: String } } }
    list_delta! { ItemDelta { removal: ItemRemoval, insertion: ItemInsertion, relocation: ItemRelocation, modification: ItemModification, row: Item, patch: ItemPatch, key: id } }

    thread_local! {
        static CAPABILITY: std::cell::Cell<Option<ApplyCapability>> = const { std::cell::Cell::new(None) };
    }

    impl DiffAlgebra<Vec<Item>> for ItemDelta {
        fn is_empty(&self) -> bool {
            ItemDelta::is_empty(self)
        }
    }

    impl ColdDiffAlgebra<Vec<Item>> for ItemDelta {
        fn inverse(&self, base: &Vec<Item>) -> Self {
            ItemDelta::inverse(self, base)
        }
    }

    impl MutationDiff<Vec<Item>> for ItemDelta {}

    impl ColdMutationDiff<Vec<Item>> for ItemDelta {
        fn absorb(&mut self, other: Self) {
            ItemDelta::absorb(self, other)
        }

        fn apply(&self, base: &mut Vec<Item>, capability: ApplyCapability) -> MutationApplyResult<()> {
            CAPABILITY.with(|cell| cell.set(Some(capability)));
            let next = self.commit_onto(base, capability)?;
            ItemDelta::retire_list(std::mem::replace(base, next));
            Ok(())
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    struct IdentityRow {
        id: String,
        value: i64,
    }

    impl Keyed for IdentityRow {
        type Key = String;
        fn key(&self) -> String {
            self.id.clone()
        }
    }

    impl RowPatch<IdentityRow> for IdentityRow {
        fn commit_into(&self, row: &mut IdentityRow, _: ApplyCapability) -> Result<(), ApplyError> {
            *row = self.clone();
            Ok(())
        }
        fn absorb(&mut self, later: Self) {
            *self = later;
        }
        fn inverse(&self, row: &IdentityRow) -> Self {
            row.clone()
        }
        fn is_empty(&self) -> bool {
            false
        }
    }

    fn capability() -> ApplyCapability {
        if CAPABILITY.with(|cell| cell.get()).is_none() {
            diff::apply_diff_cold(&ItemDelta::default(), &Vec::new()).expect("the empty delta applies");
        }
        CAPABILITY.with(|cell| cell.get()).expect("the central applier handed the delta its capability")
    }

    fn commit(delta: &ItemDelta, base: &[Item]) -> Result<Vec<Item>, String> {
        diff::apply_diff_cold(delta, &base.to_vec()).map_err(|error| format!("{error:?}"))
    }

    fn number(value: &Json, key: &str) -> Result<i64, String> {
        match value.get(key) {
            Some(Json::Number(number)) => Ok(*number as i64),
            _ => Err(format!("{value:?} carries no number {key}")),
        }
    }

    fn index(value: &Json, key: &str) -> Result<usize, String> {
        usize::try_from(number(value, key)?).map_err(|_| format!("{value:?} carries a negative {key}"))
    }

    fn members(value: &Json, key: &str) -> Vec<Json> {
        value.array(key)
    }

    fn object(entries: Vec<(&str, Json)>) -> Json {
        Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn whole(value: i64) -> Json {
        Json::Number(value as f64)
    }

    fn identity_row(value: &Json) -> Result<IdentityRow, String> {
        Ok(IdentityRow { id: value.str("id"), value: number(value, "value")? })
    }

    fn identity_rows(values: &[Json]) -> Result<Vec<IdentityRow>, String> {
        values.iter().map(identity_row).collect()
    }

    fn identity_json(rows: &[IdentityRow]) -> Json {
        Json::Array(rows.iter().map(|row| object(vec![("id", Json::String(row.id.clone())), ("value", whole(row.value))])).collect())
    }

    fn part(value: &Json) -> Result<Part, String> {
        Ok(Part { id: value.str("id"), weight: number(value, "weight")? })
    }

    fn item(value: &Json) -> Result<Item, String> {
        Ok(Item { id: value.str("id"), value: number(value, "value")?, label: value.str("label"), parts: members(value, "parts").iter().map(part).collect::<Result<_, _>>()? })
    }

    fn items(values: &[Json]) -> Result<Vec<Item>, String> {
        values.iter().map(item).collect()
    }

    fn items_json(rows: &[Item]) -> Json {
        Json::Array(rows.iter().map(|row| object(vec![
            ("id", Json::String(row.id.clone())),
            ("value", whole(row.value)),
            ("label", Json::String(row.label.clone())),
            ("parts", Json::Array(row.parts.iter().map(|part| object(vec![("id", Json::String(part.id.clone())), ("weight", whole(part.weight))])).collect())),
        ])).collect())
    }

    fn part_delta(value: &Json) -> Result<PartDelta, String> {
        let mut delta = PartDelta::default();
        for entry in members(value, "removed") {
            delta.removed.push(PartRemoval { id: entry.str("id"), index: index(&entry, "index")? });
        }
        for entry in members(value, "inserted") {
            let row = entry.get("row").ok_or("an insertion carries no row")?;
            delta.inserted.push(PartInsertion { index: index(&entry, "index")?, row: part(row)? });
        }
        for entry in members(value, "moved") {
            delta.moved.push(PartRelocation { id: entry.str("id"), from: index(&entry, "from")?, to: index(&entry, "to")? });
        }
        for entry in members(value, "modified") {
            let patch = entry.get("patch").ok_or("a modification carries no patch")?;
            let weight = match patch.get("weight") {
                Some(Json::Number(number)) => Some(*number as i64),
                _ => None,
            };
            delta.modified.push(PartModification { id: entry.str("id"), patch: PartPatch { weight } });
        }
        Ok(delta)
    }

    fn item_modification(value: &Json) -> Result<ItemModification, String> {
        let patch = value.get("patch").ok_or("a modification carries no patch")?;
        let scalar = match patch.get("value") {
            Some(Json::Number(number)) => Some(*number as i64),
            _ => None,
        };
        let label = match patch.get("label") {
            Some(Json::String(text)) => Some(text.clone()),
            _ => None,
        };
        let parts = match patch.get("parts") {
            Some(parts) => part_delta(parts)?,
            None => PartDelta::default(),
        };
        Ok(ItemModification { id: value.str("id"), patch: ItemPatch { value: scalar, parts, label } })
    }

    fn expect(id: &str, what: &str, actual: &Json, wanted: &Json) -> Result<(), String> {
        if actual.to_string() == wanted.to_string() {
            Ok(())
        } else {
            Err(format!("{id}: {what} expected {} got {}", wanted.to_string(), actual.to_string()))
        }
    }

    pub fn whole_row_replay_preserves_identities(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(IDENTITY)?;
        let mut rows: Vec<(String, Json)> = Vec::new();
        for vector in document.array("vectors") {
            let id = vector.str("id");
            let base = identity_rows(&members(&vector, "base"))?;
            let original = base.clone();
            let mut delta = Parts::<IdentityRow, IdentityRow>::default();
            for patch in members(&vector, "patches") {
                let row = patch.get("row").ok_or("a patch carries no row")?;
                delta.modified.push((patch.str("target"), identity_row(row)?));
            }
            let result = delta.commit_onto(&base, capability());
            let accepted = result.is_ok();
            if vector.get("accepted") != Some(&Json::Bool(accepted)) {
                return Err(format!("{id}: acceptance is {accepted}"));
            }
            let actual = result.as_ref().unwrap_or(&base);
            expect(&id, "rows", &identity_json(actual), vector.get("expected").ok_or("a vector carries no expected rows")?)?;
            if base != original {
                return Err(format!("{id}: the base rows were not preserved"));
            }
            let restored = match result {
                Ok(next) => delta.inverse(&base).commit_onto(&next, capability()).map_err(|error| format!("{id}: inverse replay refused: {error:?}"))?,
                Err(_) => base.clone(),
            };
            if restored != base {
                return Err(format!("{id}: the inverse did not restore the base rows"));
            }
            rows.push((id, object(vec![("accepted", Json::Bool(accepted)), ("rows", identity_json(actual)), ("restored", identity_json(&restored))])));
        }
        Ok(Outcome::projection(Json::Object(rows)))
    }

    pub fn nested_patches_compose_and_invert(ctx: &Context) -> Result<Outcome, String> {
        let document = ctx.input_json(NESTED)?;
        let mut rows: Vec<(String, Json)> = Vec::new();
        for vector in document.array("vectors") {
            let id = vector.str("id");
            let base = items(&members(&vector, "base"))?;
            let delta = ItemDelta { modified: members(&vector, "patches").iter().map(item_modification).collect::<Result<_, _>>()?, ..Default::default() };
            let next = commit(&delta, &base)?;
            expect(&id, "forward projection", &items_json(&next), vector.get("expected").ok_or("a vector carries no expected rows")?)?;
            let restored = commit(&delta.inverse(&base), &next)?;
            let mut sum = ItemDelta::default();
            for patch in &delta.modified {
                sum.absorb(ItemDelta::modification(patch.id.clone(), patch.patch.clone()));
            }
            let composed = commit(&sum, &base)?;
            let composed_restored = commit(&sum.inverse(&base), &composed)?;
            if restored != base || composed != next || composed_restored != base {
                return Err(format!("{id}: the inverse or the composition disagrees with the sequential replay"));
            }
            rows.push((id, object(vec![("forward", items_json(&next)), ("restored", items_json(&restored)), ("composed", items_json(&composed)), ("composedRestored", items_json(&composed_restored))])));
        }
        Ok(Outcome::projection(Json::Object(rows)))
    }
}

/// 🔌️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("whole-row-replay-preserves-identities", subject::whole_row_replay_preserves_identities)
        .subject("nested-patches-compose-and-invert", subject::nested_patches_compose_and_invert);
    adapter
}
