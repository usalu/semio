import json, os, subprocess, sys
root = "/Users/ueli/Documents/semio"
repo = sys.argv[2]
package = os.path.join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript")
fixture = sys.argv[1]
document = json.load(open(fixture))
cases = []
for flags in (["--plugins", "2", "--extensions", "2"], ["--plugins", "1", "--extensions", "3", "--seed", "7"], ["--plugins", "0", "--extensions", "0"]):
    output = subprocess.run([repo, "./📜️script.ts", "preview-generated", *flags], cwd=package, check=True, capture_output=True, text=True).stdout
    cases.append({"args": flags, "output": output.strip().splitlines()[-1]})
document["preview"] = cases
json.dump(document, open(fixture, "w"), ensure_ascii=False, indent=1)
open(fixture, "a").write("\n")
print(len(cases), [len(c["output"]) for c in cases])
