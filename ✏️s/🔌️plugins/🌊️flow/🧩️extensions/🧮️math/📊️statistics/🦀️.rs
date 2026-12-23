//! 📊️ Statistics over a list of numbers, gathered in slices so long lists report progress and can be cancelled.

use super::declaration::{boolean, channel, list, Declaration, NUMBER};
use super::output;
use super::retained::{retained_operator, Kernel};
use flow_extension_sdk::authoring::{read_boolean, read_integer};
use neural_engine::{ChannelSpec, Dictionary, EvalError, Registry, SCHEMA_KEY};
use semio_framework_value::DslValue;

/// 📚️ Longest list one operator reads or writes.
pub(super) const MAXIMUM_ITEMS: usize = 100_000;
/// 🍰️ Items handled in one slice.
pub(super) const SLICE: usize = 256;
const MAXIMUM_BINS: i64 = 10_000;

/// ➕️ Running sum that keeps what each addition rounds away. @see https://doi.org/10.1002/zamm.19740540106
#[derive(Clone, Copy, Default)]
pub(super) struct Compensated {
    total: f64,
    lost: f64,
}

impl Compensated {
    /// ➕️ Adds one number.
    pub(super) fn add(&mut self, value: f64) {
        let total = self.total + value;
        self.lost += if self.total.abs() >= value.abs() { (self.total - total) + value } else { (value - total) + self.total };
        self.total = total;
    }

    /// 🟰️ The sum so far.
    pub(super) fn value(self) -> f64 {
        self.total + self.lost
    }
}

fn total(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = Compensated::default();
    values.for_each(|value| sum.add(value));
    sum.value()
}

/// 📥️ Collects the numbers of a list dictionary slice by slice, in index order.
#[derive(Default)]
struct Numbers {
    rank: usize,
    entries: Vec<(usize, f64)>,
    remaining: usize,
}

impl Numbers {
    fn step(&mut self, list: &Dictionary) -> Result<Option<Vec<f64>>, EvalError> {
        if list.len() > MAXIMUM_ITEMS + 1 {
            return Err(EvalError::InvalidInput(format!("the list has more than {MAXIMUM_ITEMS} items")));
        }
        for _ in 0..SLICE {
            let Some((key, value)) = list.entry_at_rank(self.rank) else {
                self.entries.sort_unstable_by_key(|(index, _)| *index);
                self.remaining = 0;
                return Ok(Some(std::mem::take(&mut self.entries).into_iter().map(|(_, value)| value).collect()));
            };
            self.rank += 1;
            if key == SCHEMA_KEY {
                continue;
            }
            if let Ok(index) = key.parse::<usize>() {
                self.entries.push((index, output::item_number(value, key)?));
            }
        }
        self.remaining = (list.len().saturating_sub(self.rank)) / SLICE + 1;
        Ok(None)
    }
}

#[derive(Clone, Copy)]
enum Measure {
    Mean,
    Median,
    Variance,
    Deviation,
    Minimum,
    Maximum,
    Product,
    CumulativeSum,
    Histogram,
}

fn mean(values: &[f64]) -> f64 {
    let count = values.len() as f64;
    let sum = total(values.iter().copied());
    if sum.is_finite() { sum / count } else { total(values.iter().map(|value| value / count)) }
}

/// 🌡️ The largest distance from the mean and the variance of the distances measured in it, so that no square overflows or vanishes.
fn spread(values: &[f64], sample: bool) -> Result<(f64, f64), EvalError> {
    if sample && values.len() < 2 {
        return Err(EvalError::InvalidInput("a sample needs at least two numbers".into()));
    }
    let mean = mean(values);
    let scale = values.iter().fold(0.0_f64, |scale, value| scale.max((value - mean).abs()));
    if scale == 0.0 {
        return Ok((0.0, 0.0));
    }
    let squares = total(values.iter().map(|value| ((value - mean) / scale).powi(2)));
    Ok((scale, squares / (values.len() - usize::from(sample)) as f64))
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 { values[middle] } else { values[middle - 1] / 2.0 + values[middle] / 2.0 }
}

fn histogram(values: &[f64], bins: usize) -> Result<DslValue, EvalError> {
    let (mut low, mut high) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
    if low == high {
        (low, high) = (low - 0.5, high + 0.5);
    }
    let width = output::finite(high - low)?;
    let edges: Vec<f64> = (0..=bins).map(|bin| if bin == bins { high } else { low + width * bin as f64 / bins as f64 }).collect();
    let mut counts = vec![0_u32; bins];
    for value in values {
        let mut bin = (((value - low) / width * bins as f64) as usize).min(bins - 1);
        while bin > 0 && *value < edges[bin] {
            bin -= 1;
        }
        while bin + 1 < bins && *value >= edges[bin + 1] {
            bin += 1;
        }
        counts[bin] += 1;
    }
    Ok(output::channels([("counts", output::list(counts.into_iter().map(|count| output::number(f64::from(count))))?), ("edges", output::list(edges.into_iter().map(output::number))?)]))
}

impl Measure {
    fn compute(self, input: &Dictionary, values: Vec<f64>) -> Result<DslValue, EvalError> {
        let one = |channel: &str, value: f64| -> Result<DslValue, EvalError> { Ok(output::channels([(channel, output::number(value)?)])) };
        match self {
            Self::Product => return one("product", values.iter().product()),
            Self::CumulativeSum => {
                let mut total = Compensated::default();
                let sums = values.into_iter().map(|value| {
                    total.add(value);
                    output::number(total.value())
                });
                return Ok(output::channels([("sums", output::list(sums)?)]));
            }
            _ => {}
        }
        if values.is_empty() {
            return Err(EvalError::InvalidInput("the list is empty".into()));
        }
        match self {
            Self::Mean => one("mean", mean(&values)),
            Self::Median => one("median", median(values)),
            Self::Variance => {
                let (scale, variance) = spread(&values, read_boolean(input, "sample")?)?;
                one("variance", variance * scale * scale)
            }
            Self::Deviation => {
                let (scale, variance) = spread(&values, read_boolean(input, "sample")?)?;
                one("deviation", variance.sqrt() * scale)
            }
            Self::Minimum => one("minimum", values.into_iter().fold(f64::INFINITY, f64::min)),
            Self::Maximum => one("maximum", values.into_iter().fold(f64::NEG_INFINITY, f64::max)),
            Self::Histogram => {
                let bins = read_integer(input, "bins")?;
                if !(1..=MAXIMUM_BINS).contains(&bins) {
                    return Err(EvalError::InvalidInput(format!("bins must be from 1 to {MAXIMUM_BINS}")));
                }
                histogram(&values, bins as usize)
            }
            Self::Product | Self::CumulativeSum => Err(EvalError::InvalidInput("the list is empty".into())),
        }
    }
}

struct Statistic {
    measure: Measure,
    numbers: Numbers,
    values: Option<Vec<f64>>,
}

impl Statistic {
    fn new(measure: Measure) -> Self {
        Self { measure, numbers: Numbers::default(), values: None }
    }
}

impl Kernel for Statistic {
    fn step(&mut self, input: &Dictionary) -> Result<Option<DslValue>, EvalError> {
        if let Some(values) = self.values.take() {
            return self.measure.compute(input, values).map(Some);
        }
        self.values = self.numbers.step(output::read_list(input, "list")?)?;
        Ok(None)
    }

    fn remaining(&self) -> usize {
        self.numbers.remaining + 1
    }
}

retained_operator!(
    /// ⚖️ Arithmetic mean.
    Mean, Statistic::new(Measure::Mean)
);
retained_operator!(
    /// 🎯️ Middle value.
    Median, Statistic::new(Measure::Median)
);
retained_operator!(
    /// 🌡️ Mean squared distance from the mean.
    Variance, Statistic::new(Measure::Variance)
);
retained_operator!(
    /// 📉️ Square root of the variance.
    StandardDeviation, Statistic::new(Measure::Deviation)
);
retained_operator!(
    /// ⤵️ Smallest number of a list.
    MinimumOf, Statistic::new(Measure::Minimum)
);
retained_operator!(
    /// ⤴️ Largest number of a list.
    MaximumOf, Statistic::new(Measure::Maximum)
);
retained_operator!(
    /// ✳️ Product of all numbers.
    Product, Statistic::new(Measure::Product)
);
retained_operator!(
    /// 🪜️ Running totals.
    CumulativeSum, Statistic::new(Measure::CumulativeSum)
);
retained_operator!(
    /// 📊️ Counts per bin of equal width.
    Histogram, Statistic::new(Measure::Histogram)
);

fn numbers_in() -> ChannelSpec {
    list("L", "List", "list", "List", NUMBER)
}

fn number_out(code: &str, abbreviation: &str, name: &str, full_name: &str) -> Vec<ChannelSpec> {
    vec![channel(code, abbreviation, name, full_name, NUMBER)]
}

const LIST: &[&[&str]] = &[&["list"]];
const SPREAD: &[&[&str]] = &[&["list", "boolean"]];

/// 📦️ Registers the statistics operators.
pub(super) fn register(registry: &mut Registry) {
    let declare = |id: &'static str, name: &'static str, abbreviation: &'static str, icon: &'static str, summary: &'static str| Declaration { id, name, abbreviation, icon, group: "Statistics", summary };
    let sample = || boolean("S", "Smpl", "sample", "Sample", false);
    declare("math.mean", "Mean", "Mean", "⚖️", "Average of the numbers of a list.").register(registry, vec![numbers_in()], number_out("M", "Mean", "mean", "Mean"), LIST, NUMBER, || Box::new(Mean));
    declare("math.median", "Median", "Med", "🎯️", "Middle value of the sorted numbers of a list.").register(registry, vec![numbers_in()], number_out("M", "Med", "median", "Median"), LIST, NUMBER, || Box::new(Median));
    declare("math.variance", "Variance", "Var", "🌡️", "Spread of a list: mean squared distance from the mean.")
        .register(registry, vec![numbers_in(), sample()], number_out("V", "Var", "variance", "Variance"), SPREAD, NUMBER, || Box::new(Variance));
    declare("math.standardDeviation", "Standard Deviation", "SDev", "📉️", "Spread of a list in the unit of its numbers.")
        .register(registry, vec![numbers_in(), sample()], number_out("D", "SDev", "deviation", "Deviation"), SPREAD, NUMBER, || Box::new(StandardDeviation));
    declare("math.minimumOf", "Smallest", "MinL", "🐜️", "Smallest number of a list.").register(registry, vec![numbers_in()], number_out("Mi", "Min", "minimum", "Minimum"), LIST, NUMBER, || Box::new(MinimumOf));
    declare("math.maximumOf", "Largest", "MaxL", "👑️", "Largest number of a list.").register(registry, vec![numbers_in()], number_out("Ma", "Max", "maximum", "Maximum"), LIST, NUMBER, || Box::new(MaximumOf));
    declare("math.product", "Product", "Prod", "✳️", "Product of all numbers of a list.").register(registry, vec![numbers_in()], number_out("P", "Prd", "product", "Product"), LIST, NUMBER, || Box::new(Product));
    declare("math.cumulativeSum", "Running Total", "CSum", "🪜️", "Sum of the numbers up to each place of a list.")
        .register(registry, vec![numbers_in()], vec![list("S", "Sums", "sums", "Sums", NUMBER)], LIST, &["list"], || Box::new(CumulativeSum));
    declare("math.histogram", "Histogram", "Hist", "📊️", "Counts the numbers of a list in bins of equal width.").register(
        registry,
        vec![numbers_in(), super::declaration::number("B", "Bins", "bins", "Bins", 10.0)],
        vec![list("C", "Cnt", "counts", "Counts", NUMBER), list("E", "Edge", "edges", "Edges", NUMBER)],
        &[&["list", "number"]],
        &["list"],
        || Box::new(Histogram),
    );
}
