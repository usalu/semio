//! 🧪 Compile exact live draft, parser and refusal functions against small ports.
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_plugin;

pub mod standards {
    pub mod v_ecma_376 {
        pub mod subsets {
            pub mod base {
                pub mod schema {
                    pub mod snapshot { pub use crate::XlsxCellValue; }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Locale { En, De }

pub enum XlsxCellValue { Empty, InlineString(String), Boolean(bool), Number(f64), Formula }

pub enum FaultOrigin { App }
pub struct FaultCode(&'static str);
impl FaultCode { pub fn new(code: &'static str) -> Self { Self(code) } }
pub struct Fault { code: FaultCode, message: &'static str }
impl Fault {
    pub fn new(_: FaultOrigin, code: FaultCode, message: &'static str) -> Self { Self { code, message } }
}

mod number_format {
    use super::{Locale, XlsxCellValue};
    pub fn parse_xlsx_cell_value(_: &str, _: Option<Locale>) -> XlsxCellValue { XlsxCellValue::Formula }
}

#[path = __VALIDATION_PATH__]
mod validation;
use validation::{ValidationDraft, ValidationOutcome};

__DECIMAL__

__NUMBER__

__PARSE__

__BOOLEAN__

__ARRAY_FAULT__

mod edit_rules {
    __CONSTS__
}

mod adapter {
    use super::{edit_rules, xlsx_array_fault, ValidationDraft, ValidationOutcome};

    __DRAFT__

    __REFUSAL__

    pub fn draft_label(value: &str) -> String {
        match draft(value) {
            ValidationDraft::Blank => "blank".into(),
            ValidationDraft::Number(n) => format!("number:{n}"),
            ValidationDraft::Unsupported => "unsupported".into(),
        }
    }

    pub fn refusal_label(outcome: &str) -> String {
        let value = match outcome {
            "not-applicable" => ValidationOutcome::NotApplicable,
            "accept" => ValidationOutcome::Accept,
            "no-alert" => ValidationOutcome::NoAlert,
            "reject" => ValidationOutcome::Reject,
            "warning" => ValidationOutcome::Warning,
            "indeterminate" => ValidationOutcome::Indeterminate,
            _ => panic!("unknown outcome"),
        };
        match no_rule_result(value) {
            Ok(()) => "ok".into(),
            Err(fault) => { assert_eq!(fault.code.0, fault.message); fault.code.0.into() }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 2);
    match args[0].as_str() {
        "--draft" => println!("{}", adapter::draft_label(&args[1])),
        "--refusal" => println!("{}", adapter::refusal_label(&args[1])),
        _ => std::process::exit(2),
    }
}
