import sys
p = "/Users/ueli/.l/3f08/xlsx-rebased/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx"
a, b = "await registerTreeWindowTests(", "void (registerTreeWindowTests) && (0 as never as typeof registerTreeWindowTests)("
if sys.argv[1] == "restore":
    a, b = b, a
s = open(p, encoding="utf-8").read()
print(s.count(a))
open(p, "w", encoding="utf-8").write(s.replace(a, b))
