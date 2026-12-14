"""usage: py-oracle.py <🐍️.py> <scenario> : runs one python oracle with a stand-in for semio_repo_test and prints its projection as JSON."""
import importlib.util, json, sys, types
class Outcome:
    def __init__(self, projection): self.projection = projection
class Adapter:
    def __init__(self, language): self.oracles = {}
    def oracle(self, name, fn): self.oracles[name] = fn; return self
mod = types.ModuleType("semio_repo_test"); mod.Adapter = Adapter; mod.Outcome = Outcome; sys.modules["semio_repo_test"] = mod
spec = importlib.util.spec_from_file_location("oracle", sys.argv[1]); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
print(json.dumps(m.adapter().oracles[sys.argv[2]](None).projection))
