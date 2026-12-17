"""🌡️ Check shared IFC temperature vectors with the production selector and SQLite."""
import json
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

domain = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc")
cases = json.loads((domain / "temperature-cases.json").read_text())
source = (domain / "📋️properties.rs").read_text()
selector = source[source.index("fn dimensional_si("):source.index("fn scalar(")]
database = sqlite3.connect(":memory:")
commands = []
for case in cases:
    (unit,) = database.execute("""
        SELECT CASE WHEN factor=1 AND symbol='K' THEN 'KELVIN'
                    WHEN factor=1 AND symbol='°C' THEN 'DEGREE_CELSIUS' END
        FROM (SELECT coalesce(?, ?) AS symbol, ? AS factor)
    """, (case["supplied"], case["declared"], case["factor"])).fetchone()
    assert unit == case["expected"], case["id"]
    expected = "None" if unit is None else f"Some({json.dumps(unit)})"
    quantity = "None" if case["supplied"] is None else f'Some({json.dumps(case["supplied"], ensure_ascii=False)})'
    commands.append(f'check({json.dumps(case["id"])}, {json.dumps(case["declared"], ensure_ascii=False)}, {float(case["factor"])}, {float(case["value"])}, {quantity}, {expected});')

prelude = """
#[derive(Clone, Copy, PartialEq, Eq)]
enum DimensionSignature { Temperature, Pressure, Length, Area, Volume, Mass, Time }
impl DimensionSignature {
    const TEMPERATURE: Self = Self::Temperature;
    const PRESSURE: Self = Self::Pressure;
    const LENGTH: Self = Self::Length;
    const LENGTH_2: Self = Self::Area;
    const LENGTH_3: Self = Self::Volume;
    const MASS: Self = Self::Mass;
    const TIME: Self = Self::Time;
}
struct CatalogueUnit { symbol: String, dimension: DimensionSignature, si_factor: f64 }
enum CatalogueValue { Decimal { value: f64 }, Quantity { value: f64, unit: CatalogueUnit } }
#[derive(Debug)]
enum IfcLibraryError { PropertyValue(String) }
"""
harness = """
fn check(id: &str, declared: &str, factor: f64, number: f64, supplied: Option<&str>, expected: Option<&str>) {
    let unit = |symbol: &str| CatalogueUnit { symbol: symbol.into(), dimension: DimensionSignature::TEMPERATURE, si_factor: factor };
    let value = match supplied {
        Some(symbol) => CatalogueValue::Quantity { value: number, unit: unit(symbol) },
        None => CatalogueValue::Decimal { value: number },
    };
    let case = dimensional_si(&value, &unit(declared), id);
    if let Some(name) = expected {
        let record = case.unwrap().unwrap();
        assert_eq!(record, (number, "IFCTHERMODYNAMICTEMPERATUREMEASURE", "THERMODYNAMICTEMPERATUREUNIT", None, name), "{id}");
        println!("{id}\t{}\t{}\t{}\t{}", record.0, record.1, record.2, record.4);
    } else {
        assert!(case.is_err(), "{id}");
    }
}
fn main() {
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="ifc-temperature-", dir=generated) as temp:
    path = Path(temp) / "main.rs"
    binary = Path(temp) / "witness"
    path.write_text(prelude + selector + harness + "\n".join(commands) + "\n}")
    compiler = shutil.which("rustc")
    if compiler is None:
        raise RuntimeError("rustc is unavailable")
    subprocess.run([compiler, "--edition=2024", "-Awarnings", str(path), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary)], capture_output=True, text=True)
if not any(generated.iterdir()):
    generated.rmdir()

if "--expect-regression" in sys.argv:
    assert result.returncode != 0 and "declared-kelvin" in result.stderr, result.stderr
    print("Reproduced the omission of declared kelvin before the production change.")
else:
    assert result.returncode == 0, result.stderr
    print(f"{len(cases)} temperature rows agreed in the production Rust selector and independent SQLite.")


if "--ifc" in sys.argv:
    import ifcopenshell
    import ifcopenshell.validate

    model = ifcopenshell.file(schema="IFC4")
    measures = {"IFCTHERMODYNAMICTEMPERATUREMEASURE": "IfcThermodynamicTemperatureMeasure"}
    for record in result.stdout.splitlines():
        id, value, measure, kind, symbol = record.split("\t")
        nominal = model.create_entity(measures[measure], float(value))
        unit = model.create_entity("IfcSIUnit", UnitType=kind, Name=symbol)
        model.create_entity("IfcPropertySingleValue", Name=id, NominalValue=nominal, Unit=unit)
    expected = {case["id"]: (case["value"], case["expected"]) for case in cases if case["expected"] is not None}
    reopened = ifcopenshell.file.from_string(model.to_string())
    validator = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(reopened, validator, express_rules=True)
    assert not validator.statements, validator.statements
    actual = {}
    for prop in reopened.by_type("IfcPropertySingleValue"):
        assert prop.NominalValue.is_a("IfcThermodynamicTemperatureMeasure")
        assert prop.Unit.is_a("IfcSIUnit") and prop.Unit.UnitType == "THERMODYNAMICTEMPERATUREUNIT" and prop.Unit.Prefix is None
        actual[prop.Name] = (prop.NominalValue.wrappedValue, prop.Unit.Name)
    assert actual == expected
    print(f"IfcOpenShell {ifcopenshell.version} EXPRESS-validated and reopened {len(actual)} records carrying the production value, measure and scale.")
