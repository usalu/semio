#!/usr/bin/env python3
"""🕳️ Test-only third-party oracle (OpenCascade via the `cadquery-ocp` wheel in a venv under the ticket, never a runtime dependency): reads the STEP files our writer produced for the cut cases and requires the volume OpenCascade measures (cubic millimetres: the files declare `.MILLI.` metres) to equal the expected cut volume and the solid to carry its void shell. Usage: step-void-oracle.py DIR."""
import sys
from pathlib import Path
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.TopAbs import TopAbs_SHELL
from OCP.TopExp import TopExp_Explorer

EXPECTED = {"through-slot": (0.975e9, 1), "corner-notch": (0.9875e9, 1), "enclosed-void": (0.9875e9, 2)}
failed = False
for name, (volume, shells) in EXPECTED.items():
    reader = STEPControl_Reader()
    assert reader.ReadFile(str(Path(sys.argv[1]) / f"{name}.step")) == IFSelect_RetDone, name
    reader.TransferRoots()
    shape = reader.OneShape()
    props = GProp_GProps()
    BRepGProp.VolumeProperties_s(shape, props)
    count, explorer = 0, TopExp_Explorer(shape, TopAbs_SHELL)
    while explorer.More():
        count, _ = count + 1, explorer.Next()
    ok = abs(props.Mass() - volume) < 1e3 and count == shells
    failed |= not ok
    print(f"{name}: volume={props.Mass():.9f} shells={count} {'ok' if ok else 'FAIL'}")
sys.exit(1 if failed else 0)
