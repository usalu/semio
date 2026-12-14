import sys, ezdwg
document = ezdwg.read(sys.argv[1] + "/turned.dwg")
for entity in document.modelspace().query("TEXT"):
    print({key: value for key, value in entity.dxf.items() if key in ("text", "insert", "height", "rotation", "oblique", "rotation_deg")})
    print(sorted(entity.dxf.keys()))
