# staged name -> live path of the NEW files of the hermetic class set (existing files are edited by edits.py).
import sys
sys.dont_write_bytecode = True
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
B = L + "/🏗️build"
BZ = B + "/🔧️tools/🏗️bazel"
H = B + "/🏃️execution/🔒️hermetic"
NEW = {
    "classes-schema.json": B + "/🏃️execution/🧬️schema/🔒️hermetic-classes.json",
    "classes-table.json": H + "/🔣️.json",
    "resolver.ts": H + "/🟦️.ts",
    "entry.ts": H + "/🚪️entry/🟦️.ts",
    "provider-typescript.ts": H + "/🔌️providers/🔷️typescript/🟦️.ts",
    "dependencies.ts": H + "/📦️dependencies/🟦️.ts",
}
OPTIONAL = {
    "test.ts": H + "/🧪️tests/🟦️.ts",
    "fixture.json": H + "/🧪️tests/🧫️fixtures/🔣️.json",
    "law.ts": BZ + "/🏃️execution/🧪️tests/🔒️classes/🟦️.ts",
}
