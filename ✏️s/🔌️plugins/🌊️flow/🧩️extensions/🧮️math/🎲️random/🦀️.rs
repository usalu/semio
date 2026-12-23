//! 🎲️ Seeded randomness: the same seed gives the same numbers on every platform.
//! @see https://prng.di.unimi.it/splitmix64.c
//! @see https://mrl.cs.nyu.edu/~perlin/noise/

use super::declaration::{channel, list, number, Declaration, NUMBER};
use super::output;
use super::retained::{retained_operator, Kernel};
use super::statistics::{MAXIMUM_ITEMS, SLICE};
use flow_extension_sdk::authoring::{number as scalar, outputs, read_integer, read_number};
use flow_extension_sdk::immediate_operator;
use neural_engine::{ChannelSpec, Dictionary, EvalError, Registry};
use semio_framework_value::DslValue;

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
const EXACT: i64 = 1 << 53;

fn splitmix64(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(GOLDEN);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn seed_state(seed: f64) -> u64 {
    splitmix64((seed + 0.0).to_bits())
}

fn element(state: u64, index: u64) -> u64 {
    splitmix64(state.wrapping_add(index.wrapping_mul(GOLDEN)))
}

/// 🎲️ The single number in [0, 1] that `math.random` derives from a seed.
pub(super) fn seeded_unit(seed: f64) -> f64 {
    seed_state(seed) as f64 / u64::MAX as f64
}

fn open_unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1_u64 << 53) as f64
}

struct RandomList {
    values: Vec<f64>,
    count: Option<usize>,
}

impl Kernel for RandomList {
    fn step(&mut self, input: &Dictionary) -> Result<Option<DslValue>, EvalError> {
        let count = match self.count {
            Some(count) => count,
            None => {
                let count = read_integer(input, "count")?;
                let count = usize::try_from(count).ok().filter(|count| *count <= MAXIMUM_ITEMS).ok_or_else(|| EvalError::InvalidInput(format!("count must be from 0 to {MAXIMUM_ITEMS}")))?;
                *self.count.insert(count)
            }
        };
        if self.values.len() == count {
            let numbers = output::list(std::mem::take(&mut self.values).into_iter().map(output::number))?;
            return Ok(Some(output::channels([("numbers", numbers)])));
        }
        let (min, max) = (read_number(input, "min")?, read_number(input, "max")?);
        let state = seed_state(read_number(input, "seed")?);
        let until = count.min(self.values.len() + SLICE);
        for index in self.values.len()..until {
            let unit = open_unit(element(state, index as u64));
            self.values.push(output::finite(min * (1.0 - unit) + max * unit)?);
        }
        Ok(None)
    }

    fn remaining(&self) -> usize {
        self.count.map_or(1, |count| count.saturating_sub(self.values.len()).div_ceil(SLICE) + 1)
    }
}

retained_operator!(
    /// 📃️ Many seeded random numbers.
    RandomListOperator, RandomList { values: Vec::new(), count: None }
);

immediate_operator!(
    /// 🎰️ Seeded whole number between two bounds, both included.
    RandomInteger, |input| {
        let (min, max) = (read_integer(input, "min")?, read_integer(input, "max")?);
        if min > max {
            return Err(EvalError::InvalidInput("min is greater than max".into()));
        }
        if min < -EXACT || max > EXACT {
            return Err(EvalError::InvalidInput("the whole number is too large".into()));
        }
        let span = (max - min) as u64 + 1;
        let offset = (u128::from(seed_state(read_number(input, "seed")?)) * u128::from(span)) >> 64;
        Ok(outputs([("integer", scalar((min + offset as i64) as f64)?)]))
    }
);

const REFERENCE: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69, 142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125,
    136, 171, 168, 68, 175, 74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76, 132, 187, 208, 89, 18, 169, 200, 196, 135, 130,
    116, 188, 159, 86, 164, 100, 109, 198, 173, 186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155,
    167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162, 241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204,
    176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141, 128, 195, 78, 66, 215, 61, 156, 180,
];

fn permutation(seed: f64) -> [u8; 256] {
    if seed == 0.0 {
        return REFERENCE;
    }
    let state = seed_state(seed);
    let mut table: [u8; 256] = std::array::from_fn(|index| index as u8);
    for index in (1..table.len()).rev() {
        let other = (u128::from(element(state, index as u64)) * (index as u128 + 1)) >> 64;
        table.swap(index, other as usize);
    }
    table
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn mix(from: f64, to: f64, t: f64) -> f64 {
    from + t * (to - from)
}

fn gradient(hash: u8, x: f64, y: f64, z: f64) -> f64 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 { y } else if h == 12 || h == 14 { x } else { z };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// 🌫️ Ken Perlin's improved gradient noise; seed 0 uses the reference permutation.
fn perlin(seed: f64, point: [f64; 3]) -> f64 {
    let table = permutation(seed);
    let at = |index: usize| usize::from(table[index & 255]);
    let [cx, cy, cz] = point.map(|value| (value.floor() as i64 & 255) as usize);
    let [x, y, z] = point.map(|value| value - value.floor());
    let [u, v, w] = [fade(x), fade(y), fade(z)];
    let (a, b) = (at(cx) + cy, at(cx + 1) + cy);
    let (aa, ab, ba, bb) = (at(a) + cz, at(a + 1) + cz, at(b) + cz, at(b + 1) + cz);
    let corner = |index: usize, dx: f64, dy: f64, dz: f64| gradient(table[index & 255], x - dx, y - dy, z - dz);
    mix(
        mix(mix(corner(aa, 0.0, 0.0, 0.0), corner(ba, 1.0, 0.0, 0.0), u), mix(corner(ab, 0.0, 1.0, 0.0), corner(bb, 1.0, 1.0, 0.0), u), v),
        mix(mix(corner(aa + 1, 0.0, 0.0, 1.0), corner(ba + 1, 1.0, 0.0, 1.0), u), mix(corner(ab + 1, 0.0, 1.0, 1.0), corner(bb + 1, 1.0, 1.0, 1.0), u), v),
        w,
    )
}

immediate_operator!(
    /// 🌫️ Smooth noise in one, two or three dimensions.
    Noise, |input| {
        let point = [read_number(input, "x")?, read_number(input, "y")?, read_number(input, "z")?];
        Ok(outputs([("noise", scalar(perlin(read_number(input, "seed")?, point))?)]))
    }
);

fn seed() -> ChannelSpec {
    number("S", "Seed", "seed", "Seed", 0.0)
}

/// 📦️ Registers the seeded random operators.
pub(super) fn register(registry: &mut Registry) {
    let declare = |id: &'static str, name: &'static str, abbreviation: &'static str, icon: &'static str, summary: &'static str| Declaration { id, name, abbreviation, icon, group: "Random", summary };
    declare("math.randomList", "Random List", "RndL", "🎟️", "Many random numbers between two bounds for a seed.").register(
        registry,
        vec![seed(), number("C", "Cnt", "count", "Count", 10.0), number("L", "Min", "min", "Minimum", 0.0), number("H", "Max", "max", "Maximum", 1.0)],
        vec![list("N", "Nums", "numbers", "Numbers", NUMBER)],
        &[&["number", "number", "number", "number"]],
        &["list"],
        || Box::new(RandomListOperator),
    );
    declare("math.randomInteger", "Random Integer", "RndI", "🎰️", "Random whole number from min to max for a seed.").register(
        registry,
        vec![seed(), number("L", "Min", "min", "Minimum", 0.0), number("H", "Max", "max", "Maximum", 10.0)],
        vec![channel("I", "Int", "integer", "Integer", NUMBER)],
        &[&["number", "number", "number"]],
        NUMBER,
        || Box::new(RandomInteger),
    );
    declare("math.noise", "Noise", "Nois", "🌫️", "Smooth random value of a position, in one to three dimensions.").register(
        registry,
        vec![number("X", "X", "x", "X", 0.0), number("Y", "Y", "y", "Y", 0.0), number("Z", "Z", "z", "Z", 0.0), seed()],
        vec![channel("N", "Nois", "noise", "Noise", NUMBER)],
        &[&["number", "number", "number", "number"]],
        NUMBER,
        || Box::new(Noise),
    );
}
