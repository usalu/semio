//! 🧮️ Semio values as named typed tables: a List of equally keyed Maps is one table, a Map of such Lists one table per key.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueSnapshot, ValueId};
use semio_s_artifact_stdio_exchange_table::{Cell, Losses, Table};
use std::collections::{HashMap, HashSet};

/// 🚫️ A value no table holds.
pub fn refuse(message: impl Into<String>) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into()))
}

/// 🔒️ Turns reported losses into a refusal, since a codec edge never drops silently.
pub fn lossless<T>(value: T, losses: Losses) -> Result<T, store::PackError> {
    match losses.into_vec().first() {
        None => Ok(value),
        Some(loss) => Err(refuse(format!("value->table: {} at {:?}", loss.code(), loss.place))),
    }
}

struct Graph<'a> {
    nodes: HashMap<&'a ValueId, &'a SemioValue>,
    visiting: HashSet<&'a ValueId>,
}

impl<'a> Graph<'a> {
    fn resolve(&mut self, value: &'a SemioValue) -> Result<&'a SemioValue, store::PackError> {
        self.visiting.clear();
        let mut value = value;
        while let SemioValue::Ref { id } = value {
            let (key, target) = self.nodes.get_key_value(id).map(|(key, target)| (*key, *target)).ok_or_else(|| refuse(format!("value->table: dangling reference {:?}", id.value)))?;
            if !self.visiting.insert(key) {
                return Err(refuse(format!("value->table: reference cycle at {:?}", id.value)));
            }
            value = target;
        }
        Ok(value)
    }

    fn cell(&mut self, value: &'a SemioValue) -> Result<Cell, store::PackError> {
        match self.resolve(value)? {
            SemioValue::Null => Ok(Cell::Empty),
            SemioValue::Bool { value } => Ok(Cell::Bool(*value)),
            SemioValue::Int { lexeme } => lexeme.parse().map(Cell::Integer).map_err(|_| refuse(format!("value->table: integer {lexeme} exceeds 64 bits"))),
            SemioValue::Float { lexeme } => lexeme.parse::<f64>().ok().filter(|number| number.is_finite()).map(Cell::Number).ok_or_else(|| refuse(format!("value->table: {lexeme} is not a finite number"))),
            SemioValue::Str { value } => Ok(Cell::Text(value.clone())),
            other => Err(refuse(format!("value->table: a cell must be a scalar, got {other:?}"))),
        }
    }

    fn table(&mut self, name: &str, value: &'a SemioValue) -> Result<Table, store::PackError> {
        let SemioValue::List { items } = self.resolve(value)? else { return Err(refuse("value->table: a table must be a List of Maps")) };
        let mut table = Table { name: name.to_string(), ..Table::default() };
        for (index, item) in items.iter().enumerate() {
            let SemioValue::Map { entries } = self.resolve(item)? else { return Err(refuse("value->table: every row must be a Map")) };
            if index == 0 {
                table.columns = entries.iter().map(|entry| entry.key.clone()).collect();
            } else if !entries.iter().map(|entry| &entry.key).eq(table.columns.iter()) {
                return Err(refuse("value->table: every row must repeat the first row's keys in order"));
            }
            let row = entries.iter().map(|entry| self.cell(&entry.value)).collect::<Result<Vec<_>, _>>()?;
            table.rows.push(row);
        }
        Ok(table)
    }
}

/// 📋️ The tables of a value document.
pub fn tables(snapshot: &SemioValueSnapshot) -> Result<Vec<Table>, store::PackError> {
    let mut graph = Graph { nodes: snapshot.nodes.iter().map(|node| (&node.id, &node.value)).collect(), visiting: HashSet::new() };
    match graph.resolve(&snapshot.root)? {
        SemioValue::Map { entries } => entries.iter().map(|entry| graph.table(&entry.key, &entry.value)).collect(),
        root => Ok(vec![graph.table("Sheet1", root)?]),
    }
}
