"""🔎 Validate a STEP solid's declared representation and physical geometry with OCCT."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path

from OCP.BRepBndLib import BRepBndLib
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepGProp import BRepGProp
from OCP.Bnd import Bnd_Box
from OCP.GProp import GProp_GProps
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.TopAbs import TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer

parser = argparse.ArgumentParser()
parser.add_argument("file", type=Path)
parser.add_argument("--schema", choices=("ap203", "ap242"), required=True)
parser.add_argument("--unit", choices=("metre", "millimetre"), required=True)
parser.add_argument("--bounds-m", type=float, nargs=6)
parser.add_argument("--volume-m3", type=float)
args = parser.parse_args()
if (args.bounds_m is None) != (args.volume_m3 is None):
    parser.error("bounds and volume must be provided together")
if args.bounds_m is not None and (not all(math.isfinite(x) for x in args.bounds_m) or not math.isfinite(args.volume_m3) or args.volume_m3 <= 0):
    parser.error("expected physical measurements must be finite and volume positive")
raw = args.file.read_bytes()
text = raw.decode("ascii")
header = text.split("ENDSEC;", 1)[0].upper()
schemas = re.findall(r"FILE_SCHEMA\s*\(\s*\(\s*'([^']+)'\s*\)\s*\)", header)
expected_schema = "CONFIG_CONTROL_DESIGN" if args.schema == "ap203" else "AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF"
if len(schemas) != 1 or schemas[0].split(" {", 1)[0] != expected_schema:
    raise ValueError(f"unexpected FILE_SCHEMA: {schemas}")
units = re.findall(r"\(\s*LENGTH_UNIT\s*\(\s*\)\s*NAMED_UNIT\s*\(\s*\*\s*\)\s*SI_UNIT\s*\(\s*(\$|\.MILLI\.)\s*,\s*\.METRE\.\s*\)\s*\)", text.upper())
prefix = "$" if args.unit == "metre" else ".MILLI."
if not units or any(unit != prefix for unit in units):
    raise ValueError(f"unexpected length units: {units}")
reader = STEPControl_Reader()
if reader.ReadFile(str(args.file)) != IFSelect_RetDone:
    raise ValueError("STEP reader refused the file")
reader.SetSystemLengthUnit(1.0)
if reader.TransferRoots() < 1:
    raise ValueError("STEP reader transferred no roots")
shape = reader.OneShape()
explorer = TopExp_Explorer(shape, TopAbs_SOLID)
solids = 0
while explorer.More():
    solids += 1
    explorer.Next()
if solids != 1 or not BRepCheck_Analyzer(shape).IsValid():
    raise ValueError(f"expected one valid solid, got {solids}")
props = GProp_GProps()
BRepGProp.VolumeProperties_s(shape, props)
box = Bnd_Box()
BRepBndLib.Add_s(shape, box)
bounds = [v / 1000 for v in (box.GetXMin(), box.GetYMin(), box.GetZMin(), box.GetXMax(), box.GetYMax(), box.GetZMax())]
volume = props.Mass() / 1e9
if args.bounds_m is not None:
    if any(not math.isclose(actual, expected, rel_tol=1e-7, abs_tol=1e-8) for actual, expected in zip(bounds, args.bounds_m)):
        raise ValueError(f"bounds differ: {bounds}")
    if not math.isclose(volume, args.volume_m3, rel_tol=1e-7, abs_tol=1e-12):
        raise ValueError(f"volume differs: {volume}")
print(json.dumps({"sha256": hashlib.sha256(raw).hexdigest(), "schema": args.schema, "declared_length_unit": args.unit, "occt_working_unit": "millimetre", "solids": solids, "valid": True, "bounds_m": bounds, "volume_m3": volume, "expected_geometry_checked": args.bounds_m is not None}))
