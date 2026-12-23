//! ↔️ Domains: a range from one number to another, its division, remapping and membership.

use super::declaration::{channel, domain, list, number, Declaration, NUMBER};
use super::functions::{fraction_between, lerp};
use super::output::{self, read_domain};
use super::retained::{retained_operator, Kernel};
use super::statistics::{MAXIMUM_ITEMS, SLICE};
use flow_extension_sdk::authoring::{boolean, number as scalar, outputs, read_integer, read_number};
use flow_extension_sdk::immediate_operator;
use neural_engine::{Dictionary, EvalError, FieldSpec, Registry, Schema};
use semio_framework_value::DslValue;

struct Divide {
    at: usize,
    count: Option<usize>,
    values: Vec<f64>,
}

impl Kernel for Divide {
    fn step(&mut self, input: &Dictionary) -> Result<Option<DslValue>, EvalError> {
        let count = match self.count {
            Some(count) => count,
            None => {
                let count = read_integer(input, "count")?;
                let count = usize::try_from(count).ok().filter(|count| (1..=MAXIMUM_ITEMS).contains(count)).ok_or_else(|| EvalError::InvalidInput(format!("count must be from 1 to {MAXIMUM_ITEMS}")))?;
                *self.count.insert(count)
            }
        };
        if self.at > count {
            let parts = output::list(self.values.windows(2).map(|bounds| output::domain(bounds[0], bounds[1])))?;
            let values = output::list(std::mem::take(&mut self.values).into_iter().map(output::number))?;
            return Ok(Some(output::channels([("parts", parts), ("values", values)])));
        }
        let (from, to) = read_domain(input, "domain")?;
        let until = (count + 1).min(self.at + SLICE);
        for index in self.at..until {
            self.values.push(output::finite(lerp(from, to, index as f64 / count as f64))?);
        }
        self.at = until;
        Ok(None)
    }

    fn remaining(&self) -> usize {
        self.count.map_or(1, |count| (count + 1).saturating_sub(self.at).div_ceil(SLICE) + 1)
    }
}

retained_operator!(
    /// 🔪️ Cuts a domain into equal parts.
    DomainDivide, Divide { at: 0, count: None, values: Vec::new() }
);

immediate_operator!(
    /// 🗺️ Maps a value from one domain to another.
    DomainRemap, |input| {
        let value = read_number(input, "value")?;
        let (from, to) = read_domain(input, "source")?;
        let (target_from, target_to) = read_domain(input, "target")?;
        if from == to {
            return Err(EvalError::InvalidInput("the source domain has no extent".into()));
        }
        let mapped = lerp(target_from, target_to, fraction_between(value, from, to));
        Ok(outputs([("mapped", scalar(mapped)?)]))
    }
);

immediate_operator!(
    /// 🥅️ Tells whether a value lies within a domain, bounds included.
    Includes, |input| {
        let value = read_number(input, "value")?;
        let (from, to) = read_domain(input, "domain")?;
        Ok(outputs([("included", boolean((from.min(to)..=from.max(to)).contains(&value)))]))
    }
);

fn schema() -> Schema {
    Schema {
        id: "domain".into(),
        module: "math".into(),
        name: "Domain".into(),
        icon: "emoji:↔️".into(),
        summary: "A range from one number to another".into(),
        fields: vec![FieldSpec::decimal_default("from", 0.0), FieldSpec::decimal_default("to", 1.0)],
    }
}

/// 📦️ Registers the domain schema and its operators.
pub(super) fn register(registry: &mut Registry) {
    registry.register_schema(schema());
    let declare = |id: &'static str, name: &'static str, abbreviation: &'static str, icon: &'static str, summary: &'static str| Declaration { id, name, abbreviation, icon, group: "Domain", summary };
    declare("math.domainDivide", "Divide Domain", "Divd", "🔪️", "Cuts a domain into equal parts and lists their bounds.").register(
        registry,
        vec![domain("D", "Dom", "domain", "Domain", 0.0, 1.0), number("C", "Cnt", "count", "Count", 10.0)],
        vec![list("P", "Part", "parts", "Parts", &["domain"]), list("V", "Vals", "values", "Values", NUMBER)],
        &[&["domain", "number"]],
        &["list"],
        || Box::new(DomainDivide),
    );
    declare("math.domainRemap", "Remap Domain", "DMap", "🔀️", "Maps a value from a source domain to a target domain.").register(
        registry,
        vec![number("V", "Val", "value", "Value", 0.0), domain("S", "Src", "source", "Source", 0.0, 1.0), domain("T", "Tgt", "target", "Target", 0.0, 1.0)],
        vec![channel("M", "Map", "mapped", "Mapped", NUMBER)],
        &[&["number", "domain", "domain"]],
        NUMBER,
        || Box::new(DomainRemap),
    );
    declare("math.includes", "Includes", "Incl", "🥅️", "Tells whether a number lies within a domain.").register(
        registry,
        vec![number("V", "Val", "value", "Value", 0.0), domain("D", "Dom", "domain", "Domain", 0.0, 1.0)],
        vec![channel("I", "Incl", "included", "Included", &["boolean"])],
        &[&["number", "domain"]],
        &["boolean"],
        || Box::new(Includes),
    );
}
