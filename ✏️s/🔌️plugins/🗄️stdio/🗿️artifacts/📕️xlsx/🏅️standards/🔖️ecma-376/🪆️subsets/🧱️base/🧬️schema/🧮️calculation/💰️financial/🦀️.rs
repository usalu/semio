//! 💰️ Computes deterministic worksheet annuity, depreciation, and yield functions.

use super::{finite, Calc, Eval, Expr, Operand, Val, DIV0, NUM, VALUE};

#[path = "cash-flow.rs"]
mod cash_flow;
mod security;
mod coupons;
#[path = "maturity-security.rs"]
mod maturity_security;
#[path = "maturity-depreciation.rs"]
mod maturity_depreciation;
#[path = "odd-last.rs"]
mod odd_last;
#[path = "odd-first.rs"]
mod odd_first;
mod euroconvert;
mod accrint;

impl Calc<'_> {
    pub(super) fn financial_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let optional = |position: usize| arguments.get(position).and_then(Option::as_ref).map_or(Ok(0.0), |argument| self.scalar(home, argument)?.number());
        let number = |position| self.argument(home, arguments, position)?.number();
        let payment_start = |position| match optional(position)? {
            0.0 => Ok(false),
            1.0 => Ok(true),
            _ => Err(NUM),
        };
        match (name, arguments.len()) {
            ("FV" | "PV" | "PMT" | "NPER", 3..=5) => {
                let rate = number(0)?;
                let second = number(1)?;
                let third = number(2)?;
                let fourth = optional(3)?;
                let start = payment_start(4)?;
                if name == "NPER" {
                    return periods(rate, second, third, fourth, start);
                }
                let annuity = Annuity::new(rate, second, start)?;
                match name {
                    "FV" => finite(-(fourth * annuity.growth + third * annuity.factor)),
                    "PV" => ratio(-(fourth + third * annuity.factor), annuity.growth),
                    "PMT" => ratio(-(fourth + third * annuity.growth), annuity.factor),
                    _ => unreachable!("recognized annuity function"),
                }
            }
            ("IPMT" | "PPMT", 4..=6) => {
                let rate = number(0)?;
                let period = number(1)?;
                let count = number(2)?;
                let present = number(3)?;
                let future = optional(4)?;
                let start = payment_start(5)?;
                if period < 1.0 || period > count {
                    return Err(NUM);
                }
                let total = Annuity::new(rate, count, start)?;
                let payment = -(future + present * total.growth) / total.factor;
                let interest = if rate == 0.0 || start && period == 1.0 {
                    0.0
                } else {
                    let elapsed = Annuity::new(rate, period - 1.0, start)?;
                    let balance = present * elapsed.growth + payment * elapsed.factor;
                    -rate * if start { balance / (1.0 + rate) } else { balance }
                };
                finite(if name == "IPMT" { interest } else { payment - interest })
            }
            ("NPV", 2..=255) => {
                let rate = number(0)?;
                let denominator = 1.0 + rate;
                if denominator == 0.0 {
                    return Err(DIV0);
                }
                let discount = denominator.recip();
                let (sum, _) = self.fold_numbers(home, &arguments[1..], (0.0, discount), |(sum, factor), flow| (flow.mul_add(factor, sum), factor * discount))?;
                finite(sum)
            }
            ("CUMIPMT" | "CUMPRINC", 6) => {
                let (rate, count, present) = (number(0)?, number(1)?, number(2)?);
                let (first, last) = (number(3)?.trunc(), number(4)?.trunc());
                let start = payment_start(5)?;
                if rate <= 0.0 || count <= 0.0 || present <= 0.0 || first < 1.0 || first > last || last > count {
                    return Err(NUM);
                }
                cumulative_payment(name, rate, count, present, first, last, start)
            }
            ("FVSCHEDULE", 2) => {
                let principal = number(0)?;
                let schedule = arguments[1].as_ref().ok_or(VALUE)?;
                match self.operand(home, schedule)? {
                    Operand::Value(rate) => scheduled(principal, rate),
                    Operand::Area(area) => self.area_values(area).try_fold(principal, |principal, rate| {
                        scheduled(principal, rate?).and_then(|value| value.number())
                    }).and_then(finite),
                }
            }
            ("ISPMT", 4) => {
                let (rate, period, count, present) = (number(0)?, number(1)?, number(2)?, number(3)?);
                if count == 0.0 { return Err(DIV0); }
                finite(-(rate * present) * (1.0 - period / count))
            }
            ("VDB", 5..=7) => {
                let (cost, salvage, life) = (number(0)?, number(1)?, number(2)?);
                let (start, end) = (number(3)?, number(4)?);
                let factor = arguments.get(5).and_then(Option::as_ref).map_or(Ok(2.0), |arg| self.scalar(home, arg)?.number())?;
                let no_switch = arguments.get(6).and_then(Option::as_ref).map_or(Ok(false), |arg| self.scalar(home, arg)?.boolean())?;
                self.variable_depreciation(cost, salvage, life, (start, end), factor, no_switch)
            }
            ("DB" | "DDB", 4 | 5) => {
                let (cost, salvage, life, period) = (number(0)?, number(1)?, number(2)?, number(3)?);
                let extra = arguments.get(4).and_then(Option::as_ref).map(|arg| self.scalar(home, arg)?.number()).transpose()?;
                if name == "DB" {
                    fixed_depreciation(cost, salvage, life, period, extra.unwrap_or(12.0))
                } else {
                    declining_depreciation(cost, salvage, life, period, extra.unwrap_or(2.0))
                }
            }
            ("DOLLARDE" | "DOLLARFR", 2) => {
                let value = number(0)?;
                let fraction = number(1)?;
                if fraction < 0.0 { return Err(NUM); }
                let fraction = fraction.trunc();
                if fraction < 1.0 { return Err(DIV0); }
                let decimal_places = 10.0_f64.powf(fraction.log10().ceil());
                finite(value.trunc() + value.fract() * if name == "DOLLARDE" {
                    decimal_places / fraction
                } else {
                    fraction / decimal_places
                })
            }
            ("SLN", 3) => ratio(number(0)? - number(1)?, number(2)?),
            ("SYD", 4) => {
                let depreciable = number(0)? - number(1)?;
                let lifetime = number(2)?;
                let period = number(3)?;
                if lifetime <= 0.0 || period <= 0.0 || period > lifetime {
                    return Err(NUM);
                }
                finite(depreciable / lifetime * (2.0 * (lifetime - period + 1.0) / (lifetime + 1.0)))
            }
            ("EFFECT" | "NOMINAL", 2) => {
                let rate = number(0)?;
                let compounds = number(1)?.trunc();
                if rate <= 0.0 || compounds < 1.0 {
                    return Err(NUM);
                }
                finite(if name == "EFFECT" { ((rate / compounds).ln_1p() * compounds).exp_m1() } else { (rate.ln_1p() / compounds).exp_m1() * compounds })
            }
            ("RRI" | "PDURATION", 3) => {
                let parameter = number(0)?;
                let present = number(1)?;
                let future = number(2)?;
                if parameter <= 0.0 || present <= 0.0 || future <= 0.0 {
                    return Err(NUM);
                }
                let log_growth = if (future - present).abs() <= present / 2.0 { ((future - present) / present).ln_1p() } else { future.ln() - present.ln() };
                finite(if name == "RRI" { (log_growth / parameter).exp_m1() } else { log_growth / parameter.ln_1p() })
            }
            _ => Err(VALUE),
        }
    }

    fn variable_depreciation(&self, cost: f64, salvage: f64, life: f64, interval: (f64, f64), factor: f64, no_switch: bool) -> Eval<Val> {
        let (start, end) = interval;
        if cost < 0.0 || salvage < 0.0 || salvage > cost || life <= 0.0 || factor <= 0.0 ||
            start < 0.0 || end < start || end > life {
            return Err(NUM);
        }
        let rate = (factor / life).min(1.0);
        if no_switch {
            let at = |period: f64| {
                let opening = declining_balance(cost, salvage, rate, period.floor());
                opening - period.fract() * declining_amount(opening, salvage, rate)
            };
            let depreciation = if start.floor() == end.floor() {
                let opening = declining_balance(cost, salvage, rate, start.floor());
                (end - start) * declining_amount(opening, salvage, rate)
            } else {
                at(start) - at(end)
            };
            return finite(depreciation);
        }
        if end > 65_536.0 { return Err(super::Fail::Unsupported); }
        let mut opening = cost;
        let mut total = 0.0;
        for period in 0..end.ceil() as u32 {
            self.spend(2)?;
            if opening <= salvage { break; }
            let period = f64::from(period);
            let remaining = opening - salvage;
            let depreciation = declining_amount(opening, salvage, rate).max(remaining / (life - period));
            let overlap = (end.min(period + 1.0) - start.max(period)).max(0.0);
            total += depreciation * overlap;
            opening = (opening - depreciation * (life - period).min(1.0)).max(salvage);
        }
        finite(total)
    }
}

fn cumulative_payment(name: &str, rate: f64, count: f64, present: f64, first: f64, last: f64, start: bool) -> Eval<Val> {
    let log_rate = rate.ln_1p();
    let annuity = |periods: f64| -(log_rate * -periods).exp_m1() / rate;
    let payment = -present / (annuity(count) * if start { 1.0 + rate } else { 1.0 });
    let first_with_interest = if start { first.max(2.0) } else { first };
    let length = (last - first_with_interest + 1.0).max(0.0);
    let offset = log_rate * (last - count);
    let discounted = offset.exp() * annuity(length);
    if name == "CUMPRINC" {
        let first_principal = if start && first == 1.0 { 1.0 } else { 0.0 };
        return finite(payment * (discounted + first_principal));
    }
    let extent = log_rate * length;
    let missed_discount = if extent < 0.0001 && length > 0.0 {
        let inverse = length.recip();
        let adjacent = 1.0 + inverse;
        let sum = extent * adjacent / 2.0
            - extent.powi(2) * adjacent * (2.0 + inverse) / 12.0
            + extent.powi(3) * adjacent.powi(2) / 24.0
            - extent.powi(4) * adjacent * (2.0 + inverse) * (3.0 + 3.0 * inverse - inverse.powi(2)) / 720.0;
        length * sum
    } else {
        length - annuity(length)
    };
    finite(payment * ((-offset.exp_m1() * length) + offset.exp() * missed_discount))
}

fn scheduled(principal: f64, rate: Val) -> Eval<Val> {
    match rate {
        Val::Num(rate) => finite(principal * (1.0 + rate)),
        Val::Empty => finite(principal),
        _ => Err(VALUE),
    }
}

fn fixed_depreciation(cost: f64, salvage: f64, life: f64, period: f64, months: f64) -> Eval<Val> {
    let (period, months) = (period.trunc(), months.trunc());
    if cost <= 0.0 || salvage < 0.0 || life <= 0.0 || period < 1.0
        || !(1.0..=12.0).contains(&months) || period > life + f64::from(u8::from(months < 12.0)) {
        return Err(NUM);
    }
    let raw_rate = if salvage == 0.0 { 1.0 } else { -((salvage.ln() - cost.ln()) / life).exp_m1() };
    let rate = (raw_rate * 1000.0).round() / 1000.0;
    let initial = cost * rate * (months / 12.0);
    if period == 1.0 { return finite(initial); }
    let book_value = (cost - initial) * (1.0 - rate).powf(period - 2.0);
    let elapsed = if period > life { (12.0 - months) / 12.0 } else { 1.0 };
    finite(book_value * rate * elapsed)
}

fn declining_depreciation(cost: f64, salvage: f64, life: f64, period: f64, factor: f64) -> Eval<Val> {
    if cost < 0.0 || salvage < 0.0 || salvage > cost || factor <= 0.0 || period < 1.0 || period > life {
        return Err(NUM);
    }
    let rate = (factor / life).min(1.0);
    let opening = declining_balance(cost, salvage, rate, period - 1.0);
    finite(declining_amount(opening, salvage, rate))
}

fn declining_balance(cost: f64, salvage: f64, rate: f64, period: f64) -> f64 {
    if period == 0.0 { return cost; }
    (cost * ((-rate).ln_1p() * period).exp()).max(salvage)
}

fn declining_amount(opening: f64, salvage: f64, rate: f64) -> f64 {
    (opening * rate).min(opening - salvage)
}

struct Annuity {
    growth: f64,
    factor: f64,
}

impl Annuity {
    fn new(rate: f64, periods: f64, start: bool) -> Eval<Self> {
        let (growth, accumulation) = if rate == 0.0 {
            (1.0, periods)
        } else if rate > -1.0 {
            let exponent = rate.ln_1p() * periods;
            (exponent.exp(), exponent.exp_m1() / rate)
        } else {
            let growth = (1.0 + rate).powf(periods);
            (growth, (growth - 1.0) / rate)
        };
        let factor = if start { accumulation * (1.0 + rate) } else { accumulation };
        if !growth.is_finite() || !factor.is_finite() {
            return Err(NUM);
        }
        Ok(Self { growth, factor })
    }
}

fn periods(rate: f64, payment: f64, present: f64, future: f64, start: bool) -> Eval<Val> {
    if rate == 0.0 {
        return ratio(-(future + present), payment);
    }
    let payment = if start { payment * (1.0 + rate) } else { payment };
    let divisor = payment + present * rate;
    if divisor == 0.0 {
        return Err(DIV0);
    }
    let change = -rate * (future + present) / divisor;
    finite(change.ln_1p() / rate.ln_1p())
}

fn ratio(numerator: f64, denominator: f64) -> Eval<Val> {
    if denominator == 0.0 {
        Err(DIV0)
    } else {
        finite(numerator / denominator)
    }
}
