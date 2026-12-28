//! 🪜️ A relational format that only grows: every later step adds whole tables or appends nullable columns. A reader takes a file
//! of its own or an earlier step, with later content empty, and refuses a newer one. A file of step 1 declares no step.
//!
//! A long history is folded by writing a filled genesis and the journal after the cut, both in today's form: no stored field ever
//! says that or when a document was folded (an older page would refuse the file); what a person is told is derived.
use super::{invalid, parse_table, validate_sqlite_database_schema, validate_sqlite_table_schema, Result, SqliteDatabase, SqliteDatabaseLimits, SqliteRow, SqliteTable, SqliteValue, ValueError, ValueRefusalKind};
use std::borrow::Cow;

/// 🆕️ The start of the message of every refusal of content a newer build wrote.
pub const NEWER_FORMAT: &str = "format.newer";

/// 🆕️ The refusal of `what`, which this build does not know.
pub fn newer_format(what: impl std::fmt::Display) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, format!("{NEWER_FORMAT}: {what}"))
}

fn step_schema(step_table: &str) -> String {
    format!("CREATE TABLE {step_table} (id INTEGER PRIMARY KEY, step INTEGER NOT NULL)")
}

/// ➕️ Accepts `newer` only as an addition to `older`: each released table keeps its columns and may append nullable ones.
pub fn require_additive_sqlite_format(older: &str, newer: &str) -> Result<()> {
    let next = SqliteDatabase::from_schema(newer)?;
    for table in SqliteDatabase::from_schema(older)?.tables {
        let released = parse_table(&table.sql)?.columns;
        let grown = parse_table(&next.table(&table.name)?.sql)?.columns;
        let kept = grown.len() >= released.len() && released.iter().zip(&grown).all(|(a, b)| a.name == b.name && a.integer_type == b.integer_type && a.real_affinity == b.real_affinity && a.not_null == b.not_null);
        if !kept || grown[released.len()..].iter().any(|column| column.not_null) {
            return Err(invalid("a format step changes a released table"));
        }
    }
    Ok(())
}

/// 📖️ Reads a database of any step of `steps`, oldest schema first, as the newest schema.
pub fn read_sqlite_format_steps<'a>(database: &'a SqliteDatabase, steps: &[&str], step_table: &str, limits: SqliteDatabaseLimits) -> Result<Cow<'a, SqliteDatabase>> {
    let Some(newest_sql) = steps.last() else { return Err(invalid("format has no step")) };
    let newest = SqliteDatabase::from_schema(newest_sql)?;
    let is_step = |table: &SqliteTable| table.name.eq_ignore_ascii_case(step_table);
    let declared = database.tables.iter().find(|table| is_step(table));
    let step = match declared {
        None => 1,
        Some(table) => {
            validate_sqlite_table_schema(table, &step_schema(step_table), limits)?;
            match usize::try_from(table.single_row()?.integer(1)?) {
                Ok(step) if step >= 2 => step,
                _ => return Err(invalid("format step")),
            }
        }
    };
    if step > steps.len() {
        return Err(newer_format(format_args!("step {step}")));
    }
    for table in database.tables.iter().filter(|table| !is_step(table)) {
        let Some(known) = newest.tables.iter().find(|known| known.name.eq_ignore_ascii_case(&table.name)) else { return Err(newer_format(format_args!("table {}", table.name))) };
        if parse_table(&table.sql)?.columns.len() > parse_table(&known.sql)?.columns.len() {
            return Err(newer_format(format_args!("columns of table {}", table.name)));
        }
    }
    let own = match declared {
        Some(_) => Cow::Owned(SqliteDatabase { tables: database.tables.iter().filter(|table| !is_step(table)).cloned().collect() }),
        None => Cow::Borrowed(database),
    };
    validate_sqlite_database_schema(&own, steps[step - 1], limits)?;
    if step == steps.len() {
        return Ok(own);
    }
    let mut tables = Vec::with_capacity(newest.tables.len());
    for next in &newest.tables {
        let mut table = next.clone();
        if let Some(held) = own.tables.iter().find(|held| held.name.eq_ignore_ascii_case(&next.name)) {
            let width = parse_table(&next.sql)?.columns.len();
            table.rows = held.rows.iter().map(|row| { let mut values = row.values.clone(); values.resize(width, SqliteValue::Null); SqliteRow { rowid: row.rowid, values } }).collect();
        }
        tables.push(table);
    }
    Ok(Cow::Owned(SqliteDatabase { tables }))
}

/// 📤️ Writes a database of the newest schema at the lowest step that holds all its content, so plain content stays readable by older builds.
pub fn write_sqlite_format_steps(database: SqliteDatabase, steps: &[&str], step_table: &str) -> Result<SqliteDatabase> {
    if steps.len() <= 1 {
        return Ok(database);
    }
    for (index, sql) in steps.iter().enumerate() {
        let mut schema = SqliteDatabase::from_schema(sql)?;
        let mut fits = true;
        for table in &database.tables {
            match schema.tables.iter_mut().find(|known| known.name.eq_ignore_ascii_case(&table.name)) {
                None => fits &= table.rows.is_empty(),
                Some(known) => {
                    let width = parse_table(&known.sql)?.columns.len();
                    fits &= table.rows.iter().all(|row| row.values.iter().skip(width).all(|value| *value == SqliteValue::Null));
                    known.rows = table.rows.iter().map(|row| SqliteRow { rowid: row.rowid, values: row.values.iter().take(width).cloned().collect() }).collect();
                }
            }
        }
        if !fits && index + 1 < steps.len() {
            continue;
        }
        if index > 0 {
            let row = SqliteRow { rowid: 1, values: vec![SqliteValue::Integer(1), SqliteValue::Integer(index as i64 + 1)] };
            schema.tables.push(SqliteTable { name: step_table.to_string(), sql: step_schema(step_table), rows: vec![row] });
        }
        return Ok(schema);
    }
    Err(invalid("format has no step"))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
