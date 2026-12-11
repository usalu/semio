ROOT = '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any'
from pathlib import Path
import re
r = Path(ROOT)
s = r / "🧬️schema"
m = s / "🧬️mutations"

def before(path, anchor, insert, marker):
    text = path.read_text(encoding="utf-8")
    if marker in text:
        return
    assert text.count(anchor) == 1, (path, anchor)
    path.write_text(text.replace(anchor, insert + anchor), encoding="utf-8")

def update(path, old, new):
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    assert text.count(old) == 1, (path, old)
    path.write_text(text.replace(old, new), encoding="utf-8")

fields = {"scope": ("string", "normWireString"), "reference": ("string", "normWireString"),
          "year": ("number", "normWireRange(normWireInteger, {\"minimum\":0,\"maximum\":4294967295})"),
          **{f"m{month:02}Hours": ("number | null", "normWireNullable(normWireNumber)") for month in range(1,13)},
          **{key: ("number | null", "normWireNullable(normWireNumber)") for key in ["supplyPowerKw","extractPowerKw","controlFactor"]}}
extra = {
    "supplyAirflowM3H": ("number | null", "normWireNullable(normWireNumber)", "null"),
    "supplyAirflowReference": ("string", "normWireString", '""'),
    "extractAirflowM3H": ("number | null", "normWireNullable(normWireNumber)", "null"),
    "extractAirflowReference": ("string", "normWireString", '""'),
    **{key: ("string", "normWireString", '""') for key in ["buildingUsePeriods","controlOperatingPeriods","operatingPeriodComparison"]},
    "fanPowerKw": ("number | null", "normWireNullable(normWireNumber)", "null"),
    "fanPowerReference": ("string | null", "normWireNullable(normWireString)", "null"),
    "filterFindings": ("string | null", "normWireNullable(normWireString)", "null"),
}
snapshot = s / "📸️snapshot/🟦️.ts"
before(snapshot, "export interface Din16798VentSystem {", "export interface Din16798MonthlyFanEvidence {\n" + "".join(f"  {field}: {typ};\n" for field,(typ,_) in fields.items()) + "}\n\n", "export interface Din16798MonthlyFanEvidence")
update(snapshot, "  inspectionEvidence: Din16798VentilationInspectionEvidence | null;", "  inspectionEvidence: Din16798VentilationInspectionEvidence | null;\n  monthlyFanEvidence: Din16798MonthlyFanEvidence | null;")
update(snapshot, "  recommendations: string;", "  recommendations: string;\n" + "\n".join(f"  {field}: {typ};" for field,(typ,_,_) in extra.items()))
before(snapshot, "export const parseDin16798VentilationInspectionEvidence:", "export const parseDin16798MonthlyFanEvidence: NormWireReader<Din16798MonthlyFanEvidence> = normWireObject<Din16798MonthlyFanEvidence>({ " + ", ".join(f"{field}: normWireRequired({reader})" for field,(_,reader) in fields.items()) + " });\n\n", "export const parseDin16798MonthlyFanEvidence:")
update(snapshot, "inspectionEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798VentilationInspectionEvidence)), () => null) });", "inspectionEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798VentilationInspectionEvidence)), () => null), monthlyFanEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798MonthlyFanEvidence)), () => null) });")
update(snapshot, "recommendations: normWireRequired(normWireString) });", "recommendations: normWireRequired(normWireString), " + ", ".join(f"{field}: normWireDefault({reader}, () => {fallback})" for field,(_,reader,fallback) in extra.items()) + " });")
delta = s / "🔺️diff/🟦️.ts"
update(delta, "type Din16798VentilationInspectionEvidence, parseDin16798VentilationInspectionEvidence,", "type Din16798MonthlyFanEvidence, parseDin16798MonthlyFanEvidence, type Din16798VentilationInspectionEvidence, parseDin16798VentilationInspectionEvidence,")
update(delta, "  clearInspectionEvidence: boolean | null;", "  clearInspectionEvidence: boolean | null;\n  monthlyFanEvidence: Din16798MonthlyFanEvidence | null;\n  clearMonthlyFanEvidence: boolean | null;")
update(delta, "clearInspectionEvidence: normWireDefault(normWireNullable(normWireBoolean), () => null) });", "clearInspectionEvidence: normWireDefault(normWireNullable(normWireBoolean), () => null), monthlyFanEvidence: normWireDefault(normWireNullable(normWireRef(() => parseDin16798MonthlyFanEvidence)), () => null), clearMonthlyFanEvidence: normWireDefault(normWireNullable(normWireBoolean), () => null) });")

aggregate = m / "🟦️.ts"
before(aggregate, "import { type ChangeVentInspectionEvidence,", """import { type ChangeVentMonthlyFanEvidence, parseChangeVentMonthlyFanEvidence } from "./📅️change-vent-monthly-fan-evidence/🧬️schema/🟦️.ts";
import { type ClearVentMonthlyFanEvidence, parseClearVentMonthlyFanEvidence } from "./🧹️clear-vent-monthly-fan-evidence/🧬️schema/🟦️.ts";
""", "import { type ChangeVentMonthlyFanEvidence,")
before(aggregate, "  | { ChangeVentInspectionEvidence:", "  | { ChangeVentMonthlyFanEvidence: ChangeVentMonthlyFanEvidence }\n  | { ClearVentMonthlyFanEvidence: ClearVentMonthlyFanEvidence }\n", "  | { ChangeVentMonthlyFanEvidence:")
before(aggregate, "  ChangeVentInspectionEvidence: parseChangeVentInspectionEvidence,", "  ChangeVentMonthlyFanEvidence: parseChangeVentMonthlyFanEvidence,\n  ClearVentMonthlyFanEvidence: parseClearVentMonthlyFanEvidence,\n", "  ChangeVentMonthlyFanEvidence: parseChangeVentMonthlyFanEvidence,")

def clone_line(path, pattern):
    text = path.read_text(encoding="utf-8")
    line = next(line for line in text.splitlines(keepends=True) if pattern in line)
    new = line.replace("VentInspectionEvidence", "VentMonthlyFanEvidence").replace("vent_inspection_evidence", "vent_monthly_fan_evidence").replace("VENT_INSPECTION_EVIDENCE", "VENT_MONTHLY_FAN_EVIDENCE").replace("vent-inspection-evidence", "vent-monthly-fan-evidence").replace("new_inspection_evidence", "new_monthly_fan_evidence").replace("new-inspection-evidence", "new-monthly-fan-evidence")
    before(path, line, new, new)

text = r / "🚪️io/📝️text/🧬️mutations/🦀️.rs"
binary = r / "🚪️io/💾️binary/🧬️mutations/🦀️.rs"
for path in [text, binary]:
    clone_line(path, "clear_vent_inspection_evidence::ClearVentInspectionEvidence};")
for action in ["Change", "Clear"]:
    clone_line(text, f"Din16798Mutation::{action}VentInspectionEvidence(p) =>")
    clone_line(text, f'"{action.lower()}-vent-inspection-evidence" =>')
    clone_line(binary, f"const TAG_{action.upper()}_VENT_INSPECTION_EVIDENCE:")
    clone_line(binary, f"Din16798Mutation::{action}VentInspectionEvidence(_) =>")
    clone_line(binary, f"Din16798Mutation::{action}VentInspectionEvidence(p) =>")
    clone_line(binary, f"TAG_{action.upper()}_VENT_INSPECTION_EVIDENCE =>")
protocol = binary.with_name("📡️.protocol.semio")
end = protocol.read_text()
if "record change-vent-monthly-fan-evidence " not in end:
    protocol.write_text(end.rstrip() + "\n\nrecord change-vent-monthly-fan-evidence tag=58\nfield vent-id\nfield new-monthly-fan-evidence\n\nrecord clear-vent-monthly-fan-evidence tag=59\nfield vent-id\n", encoding="utf-8")

for path in (text, r/"🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs", m/"🧪️tests/🔬️unit/🦀️.rs"):
    text_value = path.read_text(encoding="utf-8")
    def add_defaults(match):
        guard, body = match.groups()
        if "original_documents:" not in body or "operating_period_comparison:" in body or ".." in body:
            return match.group()
        return guard + body.rstrip().rstrip(",") + ", ..Default::default() }"
    result = re.sub(r"(VentilationInspectionEvidence \{)([^{}]+)\}", add_defaults, text_value)
    if result != text_value:
        path.write_text(result, encoding="utf-8")
