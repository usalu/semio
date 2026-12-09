import glob, json, os, subprocess, sys
root = "/Users/ueli/Documents/semio"
ticket = os.path.join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END")
out = os.path.join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🏭️generate/🧫️fixtures/🔣️.json")
bun = glob.glob(os.path.join(root, ".cache/b/t/m/bun/*/bun"))[0]
scratch = os.path.join(ticket, "🗑️generated")
os.makedirs(scratch, exist_ok=True)
def run(cmd, target):
    subprocess.run(cmd + [target], check=True, cwd=root, stdout=subprocess.DEVNULL)
    return json.load(open(target))
nextest = run(["node", os.path.join(ticket, "workspace-port-a-config-oracle.mjs")], os.path.join(scratch, "nextest.json"))
glue = run([bun, os.path.join(ticket, "workspace-port-a-glue-oracle.ts")], os.path.join(scratch, "glue.json"))
aggregate = run(["node", os.path.join(ticket, "workspace-port-a-aggregate-oracle.mjs")], os.path.join(scratch, "aggregate.json"))
inputs = json.load(open(os.path.join(ticket, "workspace-port-a-config-inputs.json")))
old = json.load(open(out))
fixture = {
    "nextest": nextest,
    "dependabot": [{"id": r["id"], "yaml": r["yaml"], "go": r["go"], "files": r["files"], "problems": r["problems"]} for r in glue["dependabot"]],
    "glue": {"files": inputs["glue"]["files"], "subsets": glue["subsets"], "dry": old["glue"]["dry"], "skipped": old["glue"]["skipped"]},
    "aggregate": aggregate,
}
json.dump(fixture, open(out, "w"), ensure_ascii=False, indent=1)
open(out, "a").write("\n")
print({k: len(v) if hasattr(v, "__len__") else v for k, v in fixture.items()})
