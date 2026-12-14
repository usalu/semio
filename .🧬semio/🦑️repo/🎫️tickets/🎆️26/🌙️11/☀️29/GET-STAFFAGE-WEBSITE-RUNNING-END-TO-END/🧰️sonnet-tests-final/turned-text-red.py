import sys, ezdxf
expected = [0.0, 90.0, -30.0]
for name in ("with", "without"):
    rotations = [round(t.dxf.rotation, 6) for t in ezdxf.readfile(f"{sys.argv[1]}/{name}.dxf").modelspace().query("TEXT")]
    print(name, rotations, "GREEN" if rotations == expected else "RED")
