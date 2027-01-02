"""💧 Check pump-energy law against the EnergyPlus 25.2 pure-water API."""
import csv
import ctypes as c
from pathlib import Path

root = Path(__file__).parent
library = root / "🗑️generated/energyplus-oracle/runtime/libenergyplusapi.dylib"
api = c.CDLL(str(library.resolve()))
api.stateNew.restype = c.c_void_p
api.initializeFunctionalAPI.argtypes = [c.c_void_p]
api.glycolNew.argtypes = [c.c_void_p, c.c_char_p]
api.glycolNew.restype = c.c_void_p
api.glycolDensity.argtypes = [c.c_void_p, c.c_void_p, c.c_double]
api.glycolDensity.restype = c.c_double
api.glycolDelete.argtypes = [c.c_void_p, c.c_void_p]
api.stateDelete.argtypes = [c.c_void_p]
state = api.stateNew()
api.initializeFunctionalAPI(state)
water = api.glycolNew(state, b"water")
try:
    with (root / "pump-density.fixture.csv").open() as source:
        for row in csv.DictReader(source):
            value = {key: float(item) for key, item in row.items()}
            density = api.glycolDensity(state, water, value["temperature_c"])
            assert abs(density - value["density_kg_m3"]) < 1e-8
            power = value["mass_flow_kg_s"] * value["head_pa"] / (density * value["efficiency"])
            assert abs(power - value["electric_w"]) < 1e-8
            print(value["temperature_c"], density, power)
finally:
    api.glycolDelete(state, water)
    api.stateDelete(state)
