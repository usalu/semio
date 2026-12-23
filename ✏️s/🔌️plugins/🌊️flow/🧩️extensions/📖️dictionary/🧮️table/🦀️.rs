//! 🧮️ Operators over tables: a list of row dictionaries or a dictionary of equally long columns.

use super::model::{equal, free_key, refuse, Entries, Inputs, Node, Pace};
use super::convert::json_text;
use neural_engine::EvalError;
use std::collections::{BTreeMap, BTreeSet};

/// 🏛️ The keys any row has, in key order.
pub async fn column_names(rows: &[(String, Entries)], pace: &mut Pace) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (_, row) in rows {
        for key in row.keys() {
            pace.tick().await;
            if !names.contains(key) {
                names.insert(key.clone());
            }
        }
    }
    names
}

/// ↔️ Turns rows into columns; a missing cell is empty.
pub async fn to_table(mut input: Inputs, pace: &mut Pace) -> Result<(Node, Node), EvalError> {
    let mut rows = input.rows("rows")?;
    let names = column_names(&rows, pace).await;
    let mut table = Entries::new();
    for name in &names {
        let mut column = Vec::with_capacity(rows.len());
        for (_, row) in &mut rows {
            pace.tick().await;
            column.push(row.remove(name).unwrap_or_default());
        }
        table.insert(name.clone(), Node::List(column));
    }
    Ok((Node::dictionary(table), Node::List(names.into_iter().map(Node::Text).collect())))
}

/// ↕️ Turns columns of one length into rows.
pub async fn from_table(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (_, table) = input.dictionary("table")?;
    let mut rows: Vec<Entries> = Vec::new();
    for (index, (name, column)) in table.into_iter().enumerate() {
        let Node::List(column) = column else { return Err(refuse(format!("the column \"{name}\" is not a list"))) };
        if index == 0 {
            rows.resize_with(column.len(), Entries::new);
        } else if column.len() != rows.len() {
            return Err(refuse(format!("the column \"{name}\" has {} cells instead of {}", column.len(), rows.len())));
        }
        for (row, cell) in rows.iter_mut().zip(column) {
            pace.tick().await;
            row.insert(name.clone(), cell);
        }
    }
    Ok(Node::List(rows.into_iter().map(Node::dictionary).collect()))
}

/// 🏛️ The cells of one column.
pub async fn column(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let rows = input.rows("rows")?;
    let name = input.text("column")?;
    if !rows.is_empty() && !rows.iter().any(|(_, row)| row.contains_key(&name)) {
        return Err(refuse(format!("no row has the column \"{name}\"")));
    }
    let mut cells = Vec::with_capacity(rows.len());
    for (_, mut row) in rows {
        pace.tick().await;
        cells.push(row.remove(&name).unwrap_or_default());
    }
    Ok(Node::List(cells))
}

/// 🎯️ The rows whose column equals a value.
pub async fn where_equals(mut input: Inputs, pace: &mut Pace) -> Result<(Node, Node), EvalError> {
    let rows = input.rows("rows")?;
    let name = input.text("column")?;
    let value = input.value("value")?;
    let mut matches = Vec::new();
    for (schema, row) in rows {
        pace.tick().await;
        let found = match row.get(&name) {
            Some(cell) => equal(cell, &value, pace).await,
            None => false,
        };
        if found {
            matches.push(Node::Map(schema, row));
        }
    }
    let count = Node::count(matches.len());
    Ok((Node::List(matches), count))
}

/// 🔗️ Joins two tables on a column; a right cell wins over a left one of the same name.
pub async fn join_by(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (left, right) = (input.rows("left")?, input.rows("right")?);
    let name = free_key(input.text("column")?)?;
    let keep_left = input.choice("mode", &["inner", "left"])? == "left";
    let mut index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (position, (_, row)) in right.iter().enumerate() {
        pace.tick().await;
        if let Some(cell) = row.get(&name).filter(|cell| !matches!(cell, Node::Null)) {
            index.entry(json_text(cell, false, pace).await).or_default().push(position);
        }
    }
    let mut joined = Vec::new();
    for (schema, row) in left {
        pace.tick().await;
        let matches = match row.get(&name).filter(|cell| !matches!(cell, Node::Null)) {
            Some(cell) => index.get(&json_text(cell, false, pace).await),
            None => None,
        };
        let Some(matches) = matches else {
            if keep_left {
                joined.push(Node::Map(schema, row));
            }
            continue;
        };
        for &position in matches {
            let mut combined = Entries::new();
            for (key, value) in row.iter().chain(&right[position].1) {
                combined.insert(key.clone(), value.copy(pace).await);
            }
            joined.push(Node::Map(schema.clone(), combined));
        }
    }
    Ok(Node::List(joined))
}
