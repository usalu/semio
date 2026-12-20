#[derive(Clone, Copy, PartialEq, Debug)]
enum Severity { Fatal, Warning }
#[derive(PartialEq, Debug)]
struct RetainedDiagnosticSpec { level: Severity, code: &'static str, message: &'static str }
impl RetainedDiagnosticSpec {
    const fn fixed(level: Severity, code: &'static str, message: &'static str) -> Self { Self { level, code, message } }
}
const ORIGINAL: RetainedDiagnosticSpec = RetainedDiagnosticSpec { level: Severity::Fatal, code: "fixed", message: "constant" };
const CONVERTED: RetainedDiagnosticSpec = RetainedDiagnosticSpec::fixed(Severity::Fatal, "fixed", "constant");
fn main() {
    assert_eq!(ORIGINAL, CONVERTED);
    for flag in [false, true] {
        let level = if flag { Severity::Fatal } else { Severity::Warning };
        let code = Some("dynamic").unwrap_or("fallback");
        let message = "text";
        assert_eq!(RetainedDiagnosticSpec { message, code, level }, RetainedDiagnosticSpec::fixed(level, code, message));
        assert_eq!(RetainedDiagnosticSpec { level: if flag { Severity::Fatal } else { Severity::Warning }, code, message }, RetainedDiagnosticSpec::fixed(if flag { Severity::Fatal } else { Severity::Warning }, code, message));
    }
}
