//! 🧾️ Energy model mutation — `ApplyBatch`: semantic mutations applied in order as ONE operation, stored by column: runs of
//! one kind name their common inputs once. A multi-edit, a deleted selection or a stamped library bundle takes one
//! operation identity whatever the number of rows.

use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🧱️ `count` mutations of one kind: the inputs all share and, per differing input, one array of `count` values.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BatchGroup {
    pub mutation: String,
    pub count: u32,
    pub shared: DslValue,
    pub columns: DslValue,
}

/// 🧾️ `apply-batch` payload: the groups in application order.
#[derive(
    Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "apply-batch")]
pub struct ApplyBatch {
    pub groups: Vec<BatchGroup>,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn apply_batch<Op: From<ApplyBatch>>(groups: Vec<BatchGroup>) -> Op {
    ApplyBatch { groups }.into()
}
//#endregion 🔖️Mutation

//#region 🔖️Columns
fn invalid(message: &str) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message.to_string())
}

fn entries(value: &DslValue) -> Result<&[(String, DslValue)], ValueError> {
    match value {
        DslValue::Object(entries) => Ok(entries),
        _ => Err(invalid("a batch group holds objects")),
    }
}

impl BatchGroup {
    /// 🪜️ The wire value of the `index`th mutation of the group.
    pub fn row(&self, index: usize) -> Result<DslValue, ValueError> {
        let mut row = vec![("mutation".to_string(), DslValue::String(self.mutation.clone()))];
        row.extend(entries(&self.shared)?.iter().cloned());
        for (key, values) in entries(&self.columns)? {
            let values = values.as_array().filter(|values| values.len() == self.count as usize).ok_or_else(|| invalid("every column holds one value per mutation"))?;
            row.push((key.clone(), values[index].clone()));
        }
        Ok(DslValue::object(row))
    }
}

impl ApplyBatch {
    /// 📤️ The mutations the batch stands for, in application order; nested batches are refused.
    pub fn operations<Op: FromValue>(&self) -> Result<Vec<Op>, ValueError> {
        let mut operations = Vec::new();
        for group in &self.groups {
            if group.mutation == "applyBatch" || group.count == 0 {
                return Err(invalid("a batch group names one or more mutations that are not batches"));
            }
            for index in 0..group.count as usize {
                operations.push(Op::from_value(group.row(index)?)?);
            }
        }
        if operations.is_empty() {
            return Err(invalid("a batch names at least one mutation"));
        }
        Ok(operations)
    }

    /// 🆔️ The ids the batch names.
    pub fn ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for group in &self.groups {
            let column = group.columns.get("id").and_then(DslValue::as_array);
            ids.extend(column.into_iter().flatten().chain(group.shared.get("id")).filter_map(DslValue::as_u64).map(|id| id.to_string()));
        }
        ids
    }
}

fn keys(row: &[(String, DslValue)]) -> Vec<&str> {
    row.iter().map(|(key, _)| key.as_str()).collect()
}

fn group_of(rows: &[Vec<(String, DslValue)>]) -> BatchGroup {
    let mut shared = Vec::new();
    let mut columns = Vec::new();
    let mut mutation = String::new();
    for (position, (key, first)) in rows[0].iter().enumerate() {
        if key == "mutation" {
            mutation = first.as_str().unwrap_or_default().to_string();
        } else if rows.iter().all(|row| row[position].1 == *first) {
            shared.push((key.clone(), first.clone()));
        } else {
            columns.push((key.clone(), DslValue::Array(rows.iter().map(|row| row[position].1.clone()).collect())));
        }
    }
    BatchGroup { mutation, count: rows.len() as u32, shared: DslValue::object(shared), columns: DslValue::object(columns) }
}

/// 🗜️ The batch standing for `operations` in this order: consecutive ones of one kind and input set share a group.
pub fn compact<Op: ToValue>(operations: &[Op]) -> Result<ApplyBatch, ValueError> {
    let rows = operations.iter().map(|operation| entries(&operation.to_value()).map(<[_]>::to_vec)).collect::<Result<Vec<_>, _>>()?;
    let kind = |row: &[(String, DslValue)]| row.iter().find(|(key, _)| key == "mutation").map(|(_, value)| value.clone());
    Ok(ApplyBatch { groups: rows.chunk_by(|a, b| kind(a) == kind(b) && keys(a) == keys(b)).map(group_of).collect() })
}
//#endregion 🔖️Columns
