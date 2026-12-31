"""🎨 Verify the shared directional effect fixture with SQLite and the native extent functions."""
import json
import math
import sqlite3
import subprocess
import sys
from pathlib import Path


def main():
    rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    native = Path(sys.argv[2]).read_text(encoding="utf-8")
    output = Path(sys.argv[3])
    source = """
#[derive(Clone, Copy)]
struct CompositeShadow { dx: f64, dy: f64, blur: f64 }
struct CompositeEffect { blur: f64, shadow: Option<CompositeShadow> }
"""
    source += native[native.index("fn shadow_reach("):native.index("#[derive(Clone,Copy)]")]
    source = source.replace("pub fn effect_", "fn effect_")
    source += "fn main() {\n"
    with sqlite3.connect(":memory:") as database:
        database.create_function("ceil", 1, math.ceil)
        for row in rows:
            effect = row["effect"]
            blur = float(effect["blur"])
            shadow = effect.get("shadow")
            if shadow is None:
                serde = "None"
                params = (blur, 0, 0.0, 0.0, 0.0)
            else:
                x, y, radius = (float(shadow[key]) for key in ("dx", "dy", "blur"))
                serde = f"Some(CompositeShadow {{ dx: {x}, dy: {y}, blur: {radius} }})"
                params = (blur, 1, x, y, radius)
            ortho = database.execute("""
                WITH extent(own, visible, dx, dy, shadow) AS (SELECT ceil(3 * ?), ?, ?, ?, 3 * ?),
                source AS (SELECT -own AS l, -own AS t, own AS r, own AS b FROM extent),
                layers AS (
                    SELECT * FROM source
                    UNION ALL
                    SELECT l + dx - shadow - 1, t + dy - shadow - 1,
                        r + dx + shadow + 1, b + dy + shadow + 1
                    FROM source, extent WHERE visible
                )
                SELECT ceil(-min(l)), ceil(-min(t)), ceil(max(r)), ceil(max(b)) FROM layers
            """, params).fetchone()
            expected = row["outsets"]
            assert list(ortho) == expected, row
            array = ", ".join(str(float(value)) for value in expected)
            source += f"let effect = CompositeEffect {{ blur: {blur}, shadow: {serde} }};\n"
            source += f"assert_eq!(effect_outsets(&effect), [{array}]);\n"
            source += f"assert_eq!(effect_spread(&effect), {float(max(expected))});\n"
    source += '}\n'
    rust = output / "native-effect-outsets.rs"
    binary = output / ("native-effect-outsets.exe" if sys.platform == "win32" else "native-effect-outsets")
    rust.write_text(source, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(rust), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)
    print(f"SQLite and native Rust verified {len(rows)} directional effect cases")


if __name__ == "__main__":
    main()
