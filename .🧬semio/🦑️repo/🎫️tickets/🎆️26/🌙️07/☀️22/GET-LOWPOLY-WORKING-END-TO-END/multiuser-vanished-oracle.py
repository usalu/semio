"""👻️ Runs the independent Python implementation of the lowpoly leaves over every committed selection and paint vector
whose outcome is applied or a warned no-op, including the vanished-target ones the differential feature does not list:
apply must give the committed after-snapshot, and apply then inverse the before-snapshot. From the checkout, run repo tools exec uv -- run --locked --group dev python <this>."""
import glob, importlib.util, json, pathlib, sys, types

root = next((parent for parent in pathlib.Path(__file__).resolve().parents if parent.name == ".🧬semio"), None)
if root is None:
    raise SystemExit("Run the replay oracle from its ticket inside the semio checkout.")
subset = root.parent / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any"
stub = types.ModuleType("semio_repo_test")
stub.Adapter = stub.Outcome = object
sys.modules["semio_repo_test"] = stub
spec = importlib.util.spec_from_file_location("lowpoly_oracle", subset / "🧪️tests/💠️mutate-lowpoly-1/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
leaf = lambda folder, name: json.loads((folder / name / "🔣️.json").read_text("utf-8"))
failures, ran = [], 0
for directory in sorted((subset / "🧪️tests/🧫️fixtures/🧬️mutations").glob("*/*")):
    kind = next((kind for kind in oracle.VANISHABLE if directory.parent.name.endswith(kind)), None)
    if kind is None or leaf(directory, "🎯️outcome")["status"] != "applied":
        continue
    ran += 1
    try:
        before = leaf(directory, "📸️snapshot/⬅️before")
        payload = oracle.payload_of(leaf(directory, "🦠️mutation"), kind)
        after = oracle.apply_mutation(before, kind, payload)
        oracle.equals_committed(kind, after, leaf(directory, "📸️snapshot/➡️after"))
        for step_kind, step_payload in oracle.inverse_mutation(before, kind, payload):
            after = oracle.apply_mutation(after, step_kind, step_payload)
        oracle.restores(kind, after, before)
    except Exception as error:
        failures.append("%s/%s: %s" % (directory.parent.name, directory.name, str(error)[:200]))
law = leaf(subset / "🧪️tests/🧫️fixtures/👻️no-op-folds", ".")
base = leaf(subset / "🧪️tests/🧫️fixtures/🧬️mutations/🚚️move-selection/🚚️moves", "📸️snapshot/⬅️before")
assert law["topology"] == oracle.topology_of(base["objects"][0]["meshState"]), "topology identity"
for case in law["cases"]:
    ran += 1
    kind = case["kind"]
    payload = case["mutation"][oracle.variant_of(kind)]
    raised = oracle.folds_as_no_op(base, kind, payload)
    if raised != case["code"] or oracle.apply_mutation(base, kind, payload) != base or oracle.inverse_mutation(base, kind, payload) != []:
        failures.append("%s %s: expected %s, got %s" % (kind, case["name"], case["code"], raised))
print("ran %d, failed %d" % (ran, len(failures)))
print("\n".join(failures))
sys.exit(1 if failures else 0)
