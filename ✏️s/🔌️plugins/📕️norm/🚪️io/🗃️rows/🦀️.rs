//! 🗃️ The flat `path`, `value`, `unit` reading of a norm snapshot and its semio table and document forms.

use crate::value::{pointer, semio_value};
use crate::NormSnapshot;
use semio_framework_dsl_record::{RecordSpec, Shape};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun, DocTableCell, DocTableRow, SemioDocumentSnapshot, STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot, STDIO_SEMIOTABLE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

/// 🏷️ One input: its JSON Pointer, its value (a scalar or an empty list or map) and the unit its schema declares.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub path: String,
    pub value: DslValue,
    pub unit: Option<&'static str>,
}

/// 📋️ Every input of `from` in declaration order.
pub fn rows<S: NormSnapshot>(from: &S) -> Vec<Row> {
    let mut out = Vec::new();
    walk(&from.to_value(), &Schema::Record(S::dsl_spec()), "", &mut out);
    out
}

enum Schema {
    Unknown,
    Record(RecordSpec),
    Shape(Shape),
}

fn folded(name: &str) -> String {
    name.chars().filter(|character| *character != '-' && *character != '_').flat_map(char::to_lowercase).collect()
}

impl Schema {
    fn copy(&self) -> Schema {
        match self {
            Schema::Unknown => Schema::Unknown,
            Schema::Record(spec) => Schema::Record(spec.clone()),
            Schema::Shape(shape) => Schema::Shape(shape.clone()),
        }
    }

    fn member(&self, key: &str, siblings: &[(String, DslValue)]) -> Schema {
        match self {
            Schema::Unknown => Schema::Unknown,
            Schema::Record(spec) => field(spec, &folded(key)).unwrap_or(Schema::Unknown),
            Schema::Shape(Shape::Block(inner)) => Schema::Shape(inner.as_ref().clone()).member(key, siblings),
            Schema::Shape(Shape::Record(producer) | Shape::Table(producer)) => Schema::Record((producer.ordinary)()).member(key, siblings),
            Schema::Shape(Shape::Map(inner)) => Schema::Shape(inner.as_ref().clone()),
            Schema::Shape(Shape::Statements(variants)) => {
                let tagged = siblings.iter().find_map(|(name, value)| match value {
                    DslValue::String(tag) if name == "kind" || name == "node" => variants.iter().find(|(keyword, _)| folded(keyword) == folded(tag)),
                    _ => None,
                });
                tagged.into_iter().chain(variants.iter()).find_map(|(_, producer)| field(&(producer.ordinary)(), &folded(key))).unwrap_or(Schema::Unknown)
            }
            Schema::Shape(_) => Schema::Unknown,
        }
    }

    fn element(&self) -> Schema {
        match self {
            Schema::Shape(Shape::Block(inner)) => Schema::Shape(inner.as_ref().clone()).element(),
            Schema::Shape(Shape::List(inner) | Shape::Tuple(inner, _)) => Schema::Shape(inner.as_ref().clone()),
            Schema::Shape(Shape::Table(producer)) => Schema::Record((producer.ordinary)()),
            other => other.copy(),
        }
    }

    fn unit(&self) -> Option<&'static str> {
        match self {
            Schema::Shape(Shape::Quantity(unit) | Shape::Angle(unit)) => Some(unit.symbol),
            Schema::Shape(Shape::Block(inner)) => Schema::Shape(inner.as_ref().clone()).unit(),
            _ => None,
        }
    }
}

fn field(spec: &RecordSpec, name: &str) -> Option<Schema> {
    spec.fields.iter().find(|field| folded(&field.key) == name).map(|field| Schema::Shape(field.shape.clone())).or_else(|| {
        spec.fields.iter().filter(|field| field.flatten).find_map(|flat| match &flat.shape {
            Shape::Record(producer) => self::field(&(producer.ordinary)(), name),
            _ => None,
        })
    })
}

fn walk(value: &DslValue, schema: &Schema, path: &str, out: &mut Vec<Row>) {
    match value {
        DslValue::Object(members) if !members.is_empty() => {
            for (key, member) in members {
                walk(member, &schema.member(key, members), &pointer(path, key), out);
            }
        }
        DslValue::Array(items) if !items.is_empty() => {
            let element = schema.element();
            for (index, item) in items.iter().enumerate() {
                walk(item, &element, &format!("{path}/{index}"), out);
            }
        }
        leaf => out.push(Row { path: path.to_string(), value: leaf.clone(), unit: schema.unit() }),
    }
}

/// 📊️ The semio table of `rows`.
pub fn table(rows: &[Row]) -> Result<SemioTableSnapshot, String> {
    let column = |name: &str| SemioTableColumn { name: name.into(), kind: SemioTableCellKind::Str };
    let text = |value: &str| SemioValue::Str { value: value.into() };
    Ok(SemioTableSnapshot {
        schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(),
        columns: vec![column("path"), column("value"), column("unit")],
        rows: rows.iter().map(|row| Ok(SemioTableRow { cells: vec![text(&row.path), semio_value(&row.value, &row.path)?, row.unit.map_or(SemioValue::Null, text)] })).collect::<Result<_, String>>()?,
    })
}

/// 📑️ The semio document of `rows` under the artifact's envelope identity.
pub fn document(identity: &str, rows: &[Row]) -> Result<SemioDocumentSnapshot, String> {
    let heading = |level: u8, text: &str| DocBlock::Heading { level, style_id: None, runs: vec![DocRun::plain(text)] };
    let cell = |text: &str| DocTableCell { blocks: vec![DocBlock::paragraph(text)] };
    let mut blocks = vec![heading(1, identity)];
    let mut current: Option<&str> = None;
    for row in rows {
        let group = row.path.split('/').nth(1).unwrap_or_default();
        if current != Some(group) {
            blocks.push(heading(2, group));
            blocks.push(DocBlock::Table { rows: Vec::new() });
            current = Some(group);
        }
        semio_value(&row.value, &row.path)?;
        let literal = semio_framework_pack_json::to_json_string(&row.value);
        if let Some(DocBlock::Table { rows }) = blocks.last_mut() {
            rows.push(DocTableRow { cells: vec![cell(&row.path), cell(&literal), cell(row.unit.unwrap_or_default())] });
        }
    }
    Ok(SemioDocumentSnapshot { schema: STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA.into(), styles: Vec::new(), images: Vec::new(), blocks })
}
