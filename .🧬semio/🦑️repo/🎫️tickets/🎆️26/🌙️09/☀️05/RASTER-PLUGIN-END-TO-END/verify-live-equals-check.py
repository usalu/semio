"""🟰️ Compares the closure files (argv = list) under a tree (argv 2, default live) with the frozen copy and prints every difference."""
import filecmp, os, sys

check = "/Users/ueli/.l/raster/check"
tree = sys.argv[2] if len(sys.argv) > 2 else "/Users/ueli/Documents/semio"
files = [line for line in open(sys.argv[1]).read().split("\n") if line]
different = [name for name in files if not os.path.exists(os.path.join(tree, name)) or not filecmp.cmp(os.path.join(tree, name), os.path.join(check, name), shallow=False)]
print(f"closure files {len(files)}; differ {len(different)}")
for name in different:
    print("DIFF", name)
