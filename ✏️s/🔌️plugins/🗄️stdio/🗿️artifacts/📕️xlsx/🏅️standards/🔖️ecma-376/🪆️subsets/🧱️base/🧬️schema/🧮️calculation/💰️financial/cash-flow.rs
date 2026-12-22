//! 💸️ Values periodic and dated cash flows with bounded discount-rate iteration.

use super::super::{finite, literal_value, Calc, Eval, Expr, Fail, Operand, Val, DIV0, NUM, VALUE};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial;

const MAX_CASH_FLOWS: usize = 1024;

#[derive(Clone, Copy)]
enum Input { Periodic, Payment, Date }

struct Flow {
    period: f64,
    amount: f64,
    log_magnitude: f64,
}

impl Flow {
    fn new(period: f64, amount: f64) -> Self {
        Self { period, amount, log_magnitude: amount.abs().ln() }
    }

    fn log_weight(&self, rate: f64) -> f64 { (-self.period).mul_add(rate, self.log_magnitude) }
}

struct Valuation {
    peak: f64,
    sum: f64,
    absolute_sum: f64,
    derivative: f64,
}

fn valuation(flows: &[Flow], rate: f64) -> Valuation {
    let peak = flows.iter().map(|flow| flow.log_weight(rate)).fold(f64::NEG_INFINITY, f64::max);
    let mut result = Valuation { peak, sum: 0.0, absolute_sum: 0.0, derivative: 0.0 };
    if !peak.is_finite() { return result; }
    for flow in flows {
        let term = (flow.log_weight(rate) - peak).exp().copysign(flow.amount);
        result.sum += term;
        result.absolute_sum += term.abs();
        result.derivative -= flow.period * term;
    }
    result
}

fn has_gains_and_losses(flows: &[Flow]) -> bool {
    flows.iter().any(|flow| flow.amount > 0.0) && flows.iter().any(|flow| flow.amount < 0.0)
}

fn solve_discount(guess: f64, steps: usize, mut evaluate: impl FnMut(f64) -> Eval<(f64, f64, f64)>) -> Eval<Val> {
    if guess <= -1.0 { return Err(NUM); }
    let mut rate = guess.ln_1p();
    for _ in 0..steps {
        let (residual, magnitude, derivative) = evaluate(rate)?;
        if magnitude > 0.0 && residual.abs() / magnitude <= 8.0 * f64::EPSILON {
            let answer = rate.exp_m1();
            return if answer > -1.0 { finite(answer) } else { Err(NUM) };
        }
        if derivative == 0.0 || !derivative.is_finite() { return Err(NUM); }
        let next = rate - (residual / derivative).clamp(-2.0, 2.0);
        if !(-37.0..=710.0).contains(&next) || next == rate { return Err(NUM); }
        rate = next;
    }
    Err(NUM)
}

struct RateEquation { periods: f64, payment: f64, present: f64, future: f64, upfront: bool }

impl RateEquation {
    fn residual(&self, log_rate: f64) -> (f64, f64, f64) {
        let n = self.periods;
        let rate = log_rate.exp_m1();
        let denominator_derivative = log_rate.exp();
        let duration = n * log_rate;
        let discount = duration > 350.0;
        let direction = if discount { -1.0 } else { 1.0 };
        let exponent = direction * duration;
        let growth = exponent.exp();
        let annuity = if log_rate == 0.0 { n } else { direction * exponent.exp_m1() / rate };
        let annuity_derivative = if log_rate.abs().max(duration.abs()) < 1e-4 {
            n * ((direction * n - 1.0) / 2.0 + log_rate * (2.0 * n * n - 3.0 * direction * n + 1.0) / 6.0)
        } else {
            (n * growth - annuity * denominator_derivative) / rate
        };
        let payment_factor = if self.upfront { denominator_derivative } else { 1.0 };
        let payment = (self.payment * payment_factor) * annuity;
        let payment_derivative = (self.payment * payment_factor) * (annuity_derivative + if self.upfront { annuity } else { 0.0 });
        let (fixed, growing) = if discount { (self.present, self.future) } else { (self.future, self.present) };
        let growing = growing * growth;
        (
            fixed + growing + payment,
            fixed.abs() + growing.abs() + payment.abs(),
            direction * growing * n + payment_derivative,
        )
    }
}

impl Calc<'_> {
    pub(in super::super) fn cash_flow_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let required = |index: usize| arguments.get(index).and_then(Option::as_ref).ok_or(VALUE);
        let guess = |index: usize| arguments.get(index).and_then(Option::as_ref).map_or(Ok(0.1), |arg| self.scalar(home, arg)?.number());
        let number = |index| self.argument(home, arguments, index)?.number();
        match (name, arguments.len()) {
            ("RATE", 3..=6) => {
                let optional = |index: usize| arguments.get(index).and_then(Option::as_ref).map_or(Ok(0.0), |arg| self.scalar(home, arg)?.number());
                let upfront = match optional(4)? { 0.0 => false, 1.0 => true, _ => return Err(NUM) };
                let equation = RateEquation { periods: number(0)?, payment: number(1)?, present: number(2)?, future: optional(3)?, upfront };
                let amounts = [equation.present, equation.payment, equation.future];
                if equation.periods <= 0.0 || !amounts.iter().any(|value| *value > 0.0) || !amounts.iter().any(|value| *value < 0.0) {
                    return Err(NUM);
                }
                solve_discount(guess(5)?, 20, |rate| {
                    self.spend(2)?;
                    Ok(equation.residual(rate))
                })
            }
            ("IRR", 1 | 2) => self.internal_return(&self.cash_flows(home, required(0)?, None)?, guess(1)?, 20),
            ("XIRR", 2 | 3) => self.internal_return(&self.cash_flows(home, required(0)?, Some(required(1)?))?, guess(2)?, 100),
            ("MIRR", 3) => self.modified_return(&self.cash_flows(home, required(0)?, None)?, number(1)?, number(2)?),
            ("XNPV", 3) => {
                let rate = number(0)?;
                if rate <= -1.0 { return Err(NUM); }
                let flows = self.cash_flows(home, required(1)?, Some(required(2)?))?;
                let log_rate = rate.ln_1p();
                let direct: f64 = flows.iter().map(|flow| flow.amount * (-flow.period * log_rate).exp()).sum();
                if direct.is_finite() { return finite(direct); }
                self.spend(2 * flows.len())?;
                let discounted = valuation(&flows, log_rate);
                if discounted.sum == 0.0 { return finite(0.0); }
                finite((discounted.sum.abs().ln() + discounted.peak).exp().copysign(discounted.sum))
            }
            _ => Err(VALUE),
        }
    }

    fn internal_return(&self, flows: &[Flow], guess: f64, max_steps: usize) -> Eval<Val> {
        if !has_gains_and_losses(flows) || !flows.iter().any(|flow| flow.period != 0.0) { return Err(NUM); }
        solve_discount(guess, max_steps, |rate| {
            self.spend(2 * flows.len())?;
            let result = valuation(flows, rate);
            Ok((result.sum, result.absolute_sum, result.derivative))
        })
    }

    fn modified_return(&self, flows: &[Flow], finance: f64, reinvest: f64) -> Eval<Val> {
        if !has_gains_and_losses(flows) { return Err(DIV0); }
        if finance <= -1.0 || reinvest <= -1.0 { return Err(NUM); }
        let years = flows.last().ok_or(DIV0)?.period;
        let finance = finance.ln_1p();
        let reinvest = reinvest.ln_1p();
        let weight = |flow: &Flow| if flow.amount > 0.0 {
            flow.log_magnitude + (years - flow.period) * reinvest
        } else {
            flow.log_weight(finance)
        };
        let mut gain_peak = f64::NEG_INFINITY;
        let mut loss_peak = f64::NEG_INFINITY;
        for flow in flows {
            if flow.amount > 0.0 { gain_peak = gain_peak.max(weight(flow)); }
            if flow.amount < 0.0 { loss_peak = loss_peak.max(weight(flow)); }
        }
        let mut gains = 0.0;
        let mut losses = 0.0;
        for flow in flows {
            if flow.amount > 0.0 { gains += (weight(flow) - gain_peak).exp(); }
            if flow.amount < 0.0 { losses += (weight(flow) - loss_peak).exp(); }
        }
        self.spend(2 * flows.len())?;
        finite(((gain_peak - loss_peak + gains.ln() - losses.ln()) / years).exp_m1())
    }

    fn cash_flows(&self, home: usize, values: &Expr, dates: Option<&Expr>) -> Eval<Vec<Flow>> {
        let values = self.cash_flow_values(home, values, if dates.is_some() { Input::Payment } else { Input::Periodic })?;
        if values.is_empty() { return Err(NUM); }
        let Some(dates) = dates else {
            return Ok(values.into_iter().enumerate().map(|(period, amount)| Flow::new(period as f64, amount)).collect());
        };
        let dates = self.cash_flow_values(home, dates, Input::Date)?;
        if values.len() != dates.len() { return Err(NUM); }
        let start = dates[0];
        values.into_iter().zip(dates).map(|(amount, date)| {
            if date < start { return Err(NUM); }
            Ok(Flow::new((date - start) / 365.0, amount))
        }).collect()
    }

    fn cash_flow_values(&self, home: usize, expression: &Expr, input: Input) -> Eval<Vec<f64>> {
        let mut values = Vec::new();
        let mut push = |value: Val| {
            self.spend(1)?;
            match (input, value) {
                (Input::Date, Val::Num(value)) => {
                    let serial = value.trunc();
                    if value < 0.0 || serial > 3_000_000.0 || xlsx_date_from_serial(serial as u64, self.workbook.date_1904).is_none() {
                        return Err(VALUE);
                    }
                    values.push(serial);
                }
                (_, Val::Num(value)) => values.push(value),
                (Input::Periodic, _) => {},
                (Input::Payment, Val::Empty) => values.push(0.0),
                _ => return Err(VALUE),
            }
            Ok(())
        };
        if let Expr::Array { values, .. } = expression {
            if values.len() > MAX_CASH_FLOWS { return Err(Fail::Unsupported); }
            for value in values { push(literal_value(value)?)?; }
        } else {
            match self.operand(home, expression)? {
                Operand::Value(value) => push(value)?,
                Operand::Area(area) => {
                    let size = u64::from(area.rows.1 - area.rows.0 + 1) * u64::from(area.cols.1 - area.cols.0 + 1);
                    if area.first_sheet != area.last_sheet || size > MAX_CASH_FLOWS as u64 { return Err(Fail::Unsupported); }
                    for row in area.rows.0..=area.rows.1 {
                        for col in area.cols.0..=area.cols.1 { push(self.cell_value(area.first_sheet, row, col)?)?; }
                    }
                }
            }
        }
        Ok(values)
    }
}
