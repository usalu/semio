"""Independent oracle of the display units: exact rational factors from their definitions, writes the fixtures and checks the Rust table."""
import json, re, sys
from decimal import Decimal
from fractions import Fraction as F
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
EDITOR = next(ROOT.glob("*s/*plugins/*energy/*artifacts/*model/*standards/*1/*subsets/*any/*editor"))
MODULE = next(EDITOR.glob("*config/*display-units"))

FT, IN, LB = F("0.3048"), F("0.0254"), F("0.45359237")
BTU = F("1055.05585262")
GAL = 231 * IN**3
MILE = 5280 * FT
INH2O = F("249.08891")
DF = F(5, 9)

DEFINITIONS = {
    "foot": "1 ft = 0.3048 m, international yard and pound agreement of 1959 (NIST SP 811, appendix B.6)",
    "inch": "1 in = 0.0254 m, international yard and pound agreement of 1959",
    "pound": "1 lb = 0.45359237 kg, international yard and pound agreement of 1959",
    "btu": "1 Btu_IT = 1055.05585262 J, from 1 cal_IT = 4.1868 J (5th International Conference on the Properties of Steam, 1956) as 4.1868 x 453.59237 x 5/9 (NIST SP 811)",
    "fahrenheit": "t/degF = t/degC x 9/5 + 32, a difference of 1 degF = 5/9 K (NIST SP 811, section B.8)",
    "gallon": "1 US gallon = 231 in3 (NIST Handbook 44, appendix C)",
    "mile": "1 mi = 5280 ft",
    "inch of water": "1 conventional inH2O = 249.08891 Pa = 25.4 mm x 9.80665 Pa/mm (NIST SP 811)",
    "kilowatt hour": "1 kWh = 3 600 000 J (SI)",
}

TABLE = [
    ("Length", "length", "m", "ft", FT),
    ("Thickness", "thickness", "m", "in", IN),
    ("Millimetre", "millimetre", "mm", "in", IN * 1000),
    ("Area", "area", "m²", "ft²", FT**2),
    ("LeakageArea", "leakageArea", "m²", "in²", IN**2),
    ("SquareCentimetre", "squareCentimetre", "cm²", "in²", IN**2 * 10**4),
    ("Volume", "volume", "m³", "ft³", FT**3),
    ("Litre", "litre", "L", "gal", GAL * 1000),
    ("Temperature", "temperature", "°C", "°F", DF),
    ("TemperatureDifference", "temperatureDifference", "K", "°F", DF),
    ("PerTemperature", "perTemperature", "1/K", "1/°F", 1 / DF),
    ("Energy", "energy", "kWh", "kBtu", BTU * 1000 / 3600000),
    ("EnergyPerArea", "energyPerArea", "kWh/m²", "kBtu/ft²", BTU * 1000 / 3600000 / FT**2),
    ("Load", "load", "kW", "kBtu/h", BTU / 3600),
    ("Capacity", "capacity", "W", "Btu/h", BTU / 3600),
    ("ElectricPowerDensity", "electricPowerDensity", "W/m²", "W/ft²", 1 / FT**2),
    ("Transmittance", "transmittance", "W/(m²·K)", "Btu/(h·ft²·°F)", BTU / 3600 / FT**2 / DF),
    ("Conductance", "conductance", "W/K", "Btu/(h·°F)", BTU / 3600 / DF),
    ("Conductivity", "conductivity", "W/(m·K)", "Btu·in/(h·ft²·°F)", BTU / 3600 / FT**2 / DF * IN),
    ("Density", "density", "kg/m³", "lb/ft³", LB / FT**3),
    ("SpecificHeat", "specificHeat", "J/(kg·K)", "Btu/(lb·°F)", BTU / (LB * DF)),
    ("AirFlow", "airFlow", "m³/s", "cfm", FT**3 / 60),
    ("AirFlowHourly", "airFlowHourly", "m³/h", "cfm", FT**3 * 60),
    ("FlowPerArea", "flowPerArea", "m³/(s·m²)", "cfm/ft²", FT / 60),
    ("FlowPerAreaHourly", "flowPerAreaHourly", "m³/(h·m²)", "cfm/ft²", FT * 60),
    ("WaterFlow", "waterFlow", "L/s", "gpm", GAL * 1000 / 60),
    ("MassFlow", "massFlow", "kg/s", "lb/h", LB / 3600),
    ("Pressure", "pressure", "Pa", "inH₂O", INH2O),
    ("PeoplePerArea", "peoplePerArea", "1/m²", "1/(1000 ft²)", 1 / (1000 * FT**2)),
    ("Mass", "mass", "kg", "lb", LB),
    ("Emissions", "emissions", "kg CO2e", "lb CO2e", LB),
    ("EmissionFactor", "emissionFactor", "g CO2e/kWh", "lb CO2e/MWh", LB),
    ("Speed", "speed", "m/s", "mph", MILE / 3600),
    ("PerSpeed", "perSpeed", "s/m", "1/mph", 3600 / MILE),
    ("PerSpeedSquared", "perSpeedSquared", "s²/m²", "1/mph²", (3600 / MILE) ** 2),
]
BY_ID = {row[1]: row for row in TABLE}
ZERO = {"temperature": F(32)}
ELECTRIC = ["maxChargeW", "max_charge_w", "newMaxDischargeW", "max_discharge_w", "capacityKwh", "capacity_kwh"]
NOTICES = [
    {"system": "si", "en": None, "de": None},
    {"system": "ip", "en": "Messages and command forms stay in SI units.", "de": "Meldungen und Befehlsformulare bleiben in SI-Einheiten."},
]


def plain(value: float) -> str:
    text = format(Decimal(repr(value)), "f")
    return text[:-2] if text.endswith(".0") else text


def forward(name: str, si: float) -> float:
    return float(F(plain(si)) / BY_ID[name][4] + ZERO.get(name, 0))


def backward(name: str, ip: float) -> float:
    return float((F(plain(ip)) - ZERO.get(name, 0)) * BY_ID[name][4])


def shown(name: str, si: str) -> str:
    return plain(float(f"{forward(name, float(si)):.6e}"))


def entered(name: str, ip: str) -> str:
    return plain(float(f"{backward(name, float(ip)):.14e}"))


KNOWN = [
    ("length", 0.3048, 1.0), ("thickness", 0.1016, 4.0), ("temperature", 20.0, 68.0), ("temperature", -40.0, -40.0), ("temperature", 100.0, 212.0),
    ("temperatureDifference", 5.0, 9.0), ("area", 9.290304, 100.0), ("volume", 28.316846592, 1000.0), ("energy", 1055.05585262 / 3600, 1.0),
    ("specificHeat", 4186.8, 1.0), ("airFlow", 0.00047194744320000003, 1.0), ("waterFlow", 0.0630901964, 1.0), ("speed", 0.44704, 1.0),
]
SAMPLES = [0.0, 1.0, -17.5, 0.003, 21.0, 1000.0, 123456.789]


def measure() -> None:
    def fixed(value: F, decimals: int, comma: bool) -> str:
        text = f"{float(value):.{decimals}f}"
        return text.replace(".", ",") if comma else text

    def ip(name: str, si: str) -> F:
        return F(si) / BY_ID[name][4] + ZERO.get(name, 0)

    figures = [{"id": name, "si": float(si), "decimals": decimals, "en": fixed(ip(name, si), decimals, False), "de": fixed(ip(name, si), decimals, True), "siEn": fixed(F(si), decimals, False)} for name, si, decimals in [("energy", "1000", 1), ("temperature", "21.5", 1), ("load", "3.5", 2), ("capacity", "15000", 0), ("energyPerArea", "120", 1), ("emissions", "500", 1), ("area", "48", 1), ("airFlow", "0.082", 0), ("capacity", "1234.4", 0), ("temperature", "-10", 1)]]
    labels = [{"id": name, "label": label, "ip": converted} for name, label, converted in [("load", "Heating load [kW]", "Heating load [kBtu/h]"), ("temperature", "Lufttemperatur [°C]", "Lufttemperatur [°F]"), ("capacity", "Strom [W]", "Strom [Btu/h]"), ("capacity", "Heating design load [W]", "Heating design load [Btu/h]"), ("airFlow", "Zuluftstrom Heizen [m³/s]", "Zuluftstrom Heizen [cfm]"), ("temperature", "Minimum [°C]", "Minimum [°F]")]]
    quotes = []
    for name, si, locale, text in [("temperature", "32", "en", "Above 32 °C [h]"), ("temperature", "10", "de", "Unter 10 °C [h]"), ("temperatureDifference", "0.2", "de", "um mehr als 0,2 K verfehlt"), ("temperatureDifference", "0.2", "en", "by more than 0.2 K; zones"), ("capacity", "1", "en", "more than 1 W of the load")]:
        def stated(value: F, symbol: str) -> str:
            out = plain(float(f"{float(value):.2e}"))
            return (out.replace(".", ",") if locale == "de" else out) + " " + symbol
        quotes.append({"id": name, "si": float(si), "locale": locale, "text": text, "ip": text.replace(stated(F(si), BY_ID[name][2]), stated(ip(name, si), BY_ID[name][3]))})
        assert quotes[-1]["ip"] != text, quotes[-1]
    content = json.dumps({"figures": figures, "labels": labels, "quotes": quotes}, ensure_ascii=False, indent=1) + "\n"
    target = next(EDITOR.glob("*results/*report/*measure")) / "🧪️tests/🧫️fixtures/🔣️.json"
    if "--write" in sys.argv:
        target.write_text(content, encoding="utf-8")
    assert target.read_text(encoding="utf-8") == content, "measure fixture differs from the oracle"
    print(f"measure: {len(figures)} figures, {len(labels)} labels, {len(quotes)} quotes")


def main() -> None:
    rows = [{"id": name, "variant": variant, "si": si, "ip": ip, "siPerIp": f"{factor.numerator}/{factor.denominator}", "siPerIpF64": float(factor), "ipZero": float(ZERO.get(name, 0))} for variant, name, si, ip, factor in TABLE]
    for name, si, ip in KNOWN:
        assert abs(forward(name, si) - ip) <= 1e-12 * max(1.0, abs(ip)), (name, si, forward(name, si), ip)
    assert abs(float(BY_ID["transmittance"][4]) - 5.678263341113487) < 1e-12
    assert abs(float(BY_ID["conductivity"][4]) - 0.14422788886428256) < 1e-12
    assert BY_ID["specificHeat"][4] == F("4186.8")
    conversions = [{"id": name, "si": si, "ip": forward(name, si), "back": si} for _, name, *_ in TABLE for si in SAMPLES]
    display = [{"id": name, "si": si, "shown": shown(name, si)} for name, si in [("length", "1"), ("length", "3.5"), ("thickness", "0.1"), ("area", "48"), ("temperature", "21"), ("temperature", "-6.7"), ("conductivity", "0.16"), ("transmittance", "3"), ("capacity", "15000"), ("density", "950"), ("leakageArea", "0.05")]]
    typed = [{"id": name, "typed": ip, "held": "", "si": entered(name, ip)} for name, ip in [("length", "1"), ("length", "10"), ("thickness", "4"), ("temperature", "68"), ("temperature", "32"), ("temperatureDifference", "9"), ("area", "100"), ("capacity", "12000"), ("transmittance", "0.35")]]
    typed += [{"id": row["id"], "typed": row["shown"], "held": row["si"], "si": row["si"]} for row in display]
    lists = [{"id": "length", "typed": "0,0,0; 10,0,0; 10,0,8", "si": "; ".join(",".join(entered("length", part) for part in vertex.split(",")) for vertex in "0,0,0; 10,0,0; 10,0,8".split("; "))}]
    text = json.dumps({"definitions": DEFINITIONS, "units": rows, "conversions": conversions, "display": display, "typed": typed, "lists": lists, "electric": ELECTRIC, "notices": NOTICES}, ensure_ascii=False, indent=1) + "\n"
    target = MODULE / "🧪️tests/🧫️fixtures/🔣️.json"
    if "--write" in sys.argv:
        target.write_text(text, encoding="utf-8")
    assert target.read_text(encoding="utf-8") == text, "fixture differs from the oracle"
    worst = 0.0
    for _, name, si_symbol, ip_symbol, factor in TABLE:
        per, zero = float(factor), float(ZERO.get(name, 0))
        for si in SAMPLES:
            back = (si / per + zero - zero) * per
            worst = max(worst, abs(back - si) / max(1.0, abs(si)))
            assert float(f"{back:.14e}") == float(f"{si:.14e}") or abs(back - si) < 1e-12, (name, si, back)
    for row in display:
        per, zero = float(BY_ID[row["id"]][4]), float(ZERO.get(row["id"], 0))
        assert plain(float(f"{float(row['si']) / per + zero:.6e}")) == row["shown"], ("f64 display differs", row)
    for row in typed:
        per, zero = float(BY_ID[row["id"]][4]), float(ZERO.get(row["id"], 0))
        assert row["held"] or plain(float(f"{(float(row['typed']) - zero) * per:.14e}")) == row["si"], ("f64 input differs", row)
    source = MODULE / "🦀️.rs"
    if source.exists():
        found = re.findall(r'row\("([^"]+)", "([^"]+)", "([^"]+)", ([0-9_.e+-]+), ([0-9_.]+)\)', source.read_text(encoding="utf-8"))
        assert [(n, s, i, float(p.replace("_", "")), float(z)) for n, s, i, p, z in found] == [(r["id"], r["si"], r["ip"], r["siPerIpF64"], r["ipZero"]) for r in rows], "Rust table differs from the oracle"
        print(f"Rust table equal: {len(found)} rows")
    print(f"{len(rows)} units, {len(conversions)} conversions, {len(display)} displayed, {len(typed)} typed, worst f64 round trip {worst:.2e}")
    if "--rows" in sys.argv:
        for r in rows:
            print(f'    row("{r["id"]}", "{r["si"]}", "{r["ip"]}", {r["siPerIpF64"]!r}, {r["ipZero"]!r}),')
        print(" ".join(variant for variant, *_ in TABLE))


main()
measure()
