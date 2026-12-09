"""📝 Authoring aid: writes the target-policy corpus (corpus.json) with hand-authored expectations."""
import json, os

W = os.path.dirname(os.path.abspath(__file__)) + "/"
MW = ["side-effecting", "mutates-workspace"]
LIVE = ["live", "drives-running-process"]
DIAG = ["diagnostic", "measures-environment"]
REMOTE = ["side-effecting", "publishes-remote"]


def n(name, mutating, live, uncached, normalized=None):
    return {"name": name, "mutating": mutating, "live": live, "uncached": uncached, "normalized": normalized if normalized is not None else name}


names = [
    n("build", False, False, MW), n("clean", True, False, MW), n("deep-clean-all", True, False, MW), n("cleanup", False, False, MW),
    n("setup", True, False, MW), n("setup-tools", True, False, MW), n("tool-setup", True, False, MW), n("resetup", False, False, MW),
    n("gc", True, False, MW), n("gcc", False, False, MW), n("prune-cache", True, False, MW), n("fuzz", True, False, MW), n("fuzzy", False, False, MW),
    n("e2e", False, True, LIVE), n("test-e2e", False, True, LIVE), n("e2e-run", False, True, LIVE), n("e2e2", False, False, MW),
    n("live", False, True, LIVE), n("go-live-now", False, True, LIVE), n("olive", False, False, MW),
    n("os", False, False, LIVE), n("semio", False, False, LIVE), n("os-extra", False, False, MW),
    n("audit", False, False, DIAG), n("audit-all", False, False, DIAG), n("auditor", False, False, MW), n("parity", False, False, DIAG), n("parity-check", False, False, DIAG),
    n("doctor", False, False, DIAG), n("test-doctor", False, False, DIAG), n("bench-x", False, False, DIAG), n("benchmark", False, False, MW),
    n("cache-report", False, False, DIAG), n("disk-report", False, False, DIAG), n("ci-baseline", False, False, DIAG), n("perf-baseline-x", False, False, DIAG),
    n("publish", False, False, REMOTE), n("deploy-prod", False, False, REMOTE), n("publisher", False, False, MW), n("redeploy", False, False, MW),
    n("Clean", False, False, MW), n("", False, False, MW),
]
normalize = [("🏭️generator-build", "generator-build"), ("🧪️test", "test"), ("plain", "plain"), ("---x", "x"), ("9lives", "9lives"), ("", ""), ("🎯️", ""), ("é-x", "x"), ("a🏭b", "a🏭b"), ("_dev", "dev")]
uncached_policy = {"uncached": ["audit", "clean"], "uncachedExact": ["os"]}
matches = [("audit", True), ("audit-x", True), ("auditx", False), ("x-audit", False), ("os", True), ("os-x", False), ("clean", True), ("clean-all", True), ("cleaner", False), ("", False)]
verify = [({"options": {"command": "bun repo verify"}}, True), ({"options": {"command": "verify"}}, True), ({"options": {"command": "'verify'"}}, True), ({"options": {"command": "bun repo verify-all"}}, False),
          ({"options": {"command": "reverify"}}, False), ({"options": {"command": "bun run --verify"}}, False), ({"options": {}}, False), ({}, False), ({"options": {"command": "bun repo verify --fix"}}, True), ({"options": {"command": "a \"verify\" b"}}, True)]
rows = [
    {"decision": {"class": "live", "reason": "drives-running-process"}, "exact": ["acceptance"]},
    {"decision": {"class": "deterministic", "reason": "pure-function-of-inputs"}, "exact": ["wasm", "generator-inputs"], "heads": ["gen"]},
    {"decision": {"class": "deterministic", "reason": "check-without-outputs"}, "heads": ["test", "check"], "tails": ["check"], "tokens": ["lint"]},
    {"decision": {"class": "side-effecting", "reason": "mutates-workspace"}, "heads": ["generator"]},
]
D = lambda c, r: {"version": 1, "class": c, "reason": r}
class_cases = [
    ("acceptance", D("live", "drives-running-process")), ("wasm", D("deterministic", "pure-function-of-inputs")), ("gen-x", D("deterministic", "pure-function-of-inputs")),
    ("gen", D("deterministic", "pure-function-of-inputs")), ("generator-x", D("side-effecting", "mutates-workspace")), ("generator-inputs", D("deterministic", "pure-function-of-inputs")),
    ("test", D("deterministic", "check-without-outputs")), ("test-all", D("deterministic", "check-without-outputs")), ("x-check", D("deterministic", "check-without-outputs")),
    ("check", D("deterministic", "check-without-outputs")), ("a-lint-b", D("deterministic", "check-without-outputs")), ("lint", D("deterministic", "check-without-outputs")),
    ("x-lint", D("deterministic", "check-without-outputs")), ("lint-x", D("deterministic", "check-without-outputs")), ("mylint", None), ("tester", None), ("unknown", None),
    ("🏭️generator-x", D("side-effecting", "mutates-workspace")), ("🧪️test", D("deterministic", "check-without-outputs")), ("generatorx", None), ("acceptance-x", None),
]
class_refusals = [
    {"name": "a row with a reason of another class", "rows": [{"decision": {"class": "live", "reason": "serves-until-stopped"}, "exact": ["bad"]}], "target": "bad", "error": "Repository target cache decision refused: live/serves-until-stopped"},
    {"name": "a row with an unknown class", "rows": [{"decision": {"class": "martian", "reason": "x"}, "heads": ["bad"]}], "target": "bad-x", "error": "Repository target cache decision refused: martian/x"},
]
policy = {"continuous": ["dev", "serve"], "uncached": ["audit", "clean", "publish"], "uncachedExact": ["os", "commit"], "cachedExact": ["hub-live-check", "setup-verify"], "targetClasses": rows}
CACHE = "metadata"


def tgt(**kw):
    return kw


def withdec(target, cls, reason):
    md = dict(target.get("metadata", {}))
    semio = dict(md.get("semio", {}))
    semio["cache"] = D(cls, reason)
    md["semio"] = semio
    return {**target, "metadata": md}


def pol(name, target, expected=None, error=None, title=None):
    return {"name": title or name, "target": name, "input": target, **({"error": error} if error else {"expected": expected})}


def decided(target, cls, reason, **extra):
    return {**withdec(target, cls, reason), **extra}


policies = []
policies.append(pol("dev", {}, decided({}, "continuous", "serves-until-stopped", cache=False, continuous=True), title="a continuous command"))
policies.append(pol("dev-ui", {"options": {"cwd": "x"}}, decided({"options": {"cwd": "x"}}, "continuous", "serves-until-stopped", cache=False, continuous=True), title="a continuous command prefix"))
policies.append(pol("🧪️dev", {}, decided({}, "continuous", "serves-until-stopped", cache=False, continuous=True), title="an emoji prefix is stripped before the continuous rule"))
policies.append(pol("development", {}, decided({}, "unclassified", "no-cache-classification", cache=False), title="a name that only starts with a continuous word is unclassified"))
policies.append(pol("test", {"cache": False, "inputs": ["x"]}, {"cache": False, "inputs": ["x"], "outputs": []}, title="an explicit cache false keeps its inputs and gains no decision"))
policies.append(pol("test", {"cache": False}, {"cache": False, "inputs": ["default"], "outputs": []}, title="an explicit cache false gets default inputs and outputs"))
policies.append(pol("test", {"cache": False, "metadata": {"semio": {"cache": D("live", "drives-running-process")}}}, {"cache": False, "inputs": ["default"], "outputs": [], "metadata": {"semio": {"cache": D("live", "drives-running-process")}}}, title="an explicit cache false keeps its declared decision"))
policies.append(pol("test", {"cache": False, "metadata": {"semio": {"cache": {"class": "deterministic"}}}}, error="Repository target cache decision refused: deterministic/undefined", title="a declared decision without a reason is refused"))
policies.append(pol("test", {"cache": False, "metadata": {"semio": {"cache": {**D("live", "drives-running-process"), "extra": 1}}}}, error="Repository target cache decision refused: live/drives-running-process", title="a declared decision with an extra key is refused"))
policies.append(pol("test", {"cache": False, "metadata": {"semio": {"cache": {**D("live", "drives-running-process"), "version": 2}}}}, error="Repository target cache decision refused: live/drives-running-process", title="a declared decision of another version is refused"))
policies.append(pol("test", {"cache": False, "metadata": {"semio": {"cache": D("live", "serves-until-stopped")}}}, error="Repository target cache decision refused: live/serves-until-stopped", title="a declared decision with a reason of another class is refused"))
for nm, (cls, rs) in [("audit", DIAG), ("audit-deep", DIAG), ("os", LIVE), ("publish", REMOTE), ("clean-cache", MW), ("commit", MW)]:
    policies.append(pol(nm, {}, decided({}, cls, rs, cache=False), title="the workspace policy refuses to replay " + nm))
policies.append(pol("hub-live-check", {}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, **withdec({}, "deterministic", "check-without-outputs")}, title="an exactly cached live-named check still replays"))
policies.append(pol("setup-verify", {}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, **withdec({}, "deterministic", "check-without-outputs")}, title="an exactly cached mutating-named check still replays"))
policies.append(pol("foo-e2e", {}, decided({}, "live", "drives-running-process", cache=False), title="a live name never replays"))
policies.append(pol("setup-docs", {}, decided({}, "side-effecting", "mutates-workspace", cache=False), title="a mutating name never replays"))
policies.append(pol("wasm", {}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, **withdec({}, "deterministic", "pure-function-of-inputs")}, title="a class deterministic target replays with default inputs"))
policies.append(pol("wasm", {"inputs": ["a"], "outputs": ["o"]}, {"inputs": ["a"], "outputs": ["o"], "cache": True, **withdec({}, "deterministic", "pure-function-of-inputs")}, title="the target's own inputs and outputs win over the defaults"))
policies.append(pol("acceptance", {}, decided({}, "live", "drives-running-process", cache=False), title="a non deterministic class never replays"))
policies.append(pol("generator-x", {}, decided({}, "side-effecting", "mutates-workspace", cache=False), title="a head class applies"))
policies.append(pol("🏭️generator-x", {}, decided({}, "side-effecting", "mutates-workspace", cache=False), title="an emoji prefix is stripped before the class lookup"))
policies.append(pol("other", {"options": {"command": "bun repo verify"}}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, **withdec({"options": {"command": "bun repo verify"}}, "deterministic", "check-without-outputs")}, title="a verify command replays as a check"))
policies.append(pol("other", {}, decided({}, "unclassified", "no-cache-classification", cache=False), title="a target nothing classifies never replays"))
dd = D("deterministic", "pure-function-of-inputs")
policies.append(pol("acceptance", {"metadata": {"semio": {"cache": dd}}}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, "metadata": {"semio": {"cache": dd}}}, title="a declared decision wins over the policy class"))
policies.append(pol("other", {"metadata": {"semio": {"cache": dd, "k": 1}, "z": 2}}, {"inputs": ["default", "^default"], "outputs": [], "cache": True, "metadata": {"semio": {"cache": dd, "k": 1}, "z": 2}}, title="a declared decision classifies an unclassified name and keeps sibling metadata"))
policies.append(pol("other", {"metadata": {"semio": {"cache": D("aggregate", "orders-prerequisites")}}}, decided({"metadata": {"semio": {"cache": D("aggregate", "orders-prerequisites")}}}, "aggregate", "orders-prerequisites", cache=False), title="a declared non deterministic decision never replays"))
policies.append(pol("audit", {"cache": True, "continuous": False}, decided({"cache": True, "continuous": False}, "diagnostic", "measures-environment", cache=False), title="the policy overrides a target that asks to be cached"))
policies.append(pol("dev", {"cache": True}, decided({}, "continuous", "serves-until-stopped", cache=False, continuous=True), title="a continuous command ignores the cache flag"))

pure = withdec({"cache": True}, "deterministic", "pure-function-of-inputs")
chk = withdec({"cache": True}, "deterministic", "check-without-outputs")
dem = lambda t: withdec({**t, "cache": False}, "side-effecting", "mutates-workspace")
outputs = [
    {"name": "no declared output demotes the target", "target": pure, "expected": dem(pure)},
    {"name": "a declared output keeps it", "target": {**pure, "outputs": ["o"]}, "expected": {**pure, "outputs": ["o"]}},
    {"name": "an empty output list demotes", "target": {**pure, "outputs": []}, "expected": dem({**pure, "outputs": []})},
    {"name": "a non list output demotes", "target": {**pure, "outputs": "o"}, "expected": dem({**pure, "outputs": "o"})},
    {"name": "a Rust build intent keeps it", "target": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustBuildIntent": {"a": 1}}}}, "expected": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustBuildIntent": {"a": 1}}}}},
    {"name": "a null Rust build intent still counts as declared", "target": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustBuildIntent": None}}}, "expected": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustBuildIntent": None}}}},
    {"name": "a Rust unit aggregate keeps it", "target": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustUnitAggregate": True}}}, "expected": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "rustUnitAggregate": True}}}},
    {"name": "a host platform output declaration keeps it", "target": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "hostPlatformOutputsV1": []}}}, "expected": {**pure, "metadata": {"semio": {**pure["metadata"]["semio"], "hostPlatformOutputsV1": []}}}},
    {"name": "a pure ordering task keeps it", "target": {**pure, "executor": "repo:noop"}, "expected": {**pure, "executor": "repo:noop"}},
    {"name": "another executor demotes", "target": {**pure, "executor": "repo:script"}, "expected": dem({**pure, "executor": "repo:script"})},
    {"name": "a check without outputs keeps it", "target": chk, "expected": chk},
    {"name": "a target that does not replay is unchanged", "target": {**pure, "cache": False}, "expected": {**pure, "cache": False}},
    {"name": "a target without a decision is unchanged", "target": {"cache": True}, "expected": {"cache": True}},
]
ex = lambda target, identity=None: {"target": {"metadata": {"semio": {"execution": target}}} if target is not None else {}, **({"identity": identity} if identity else {})}
executions = [
    {"name": "no declaration", **ex(None), "kind": None},
    {"name": "a source owner", **ex({"version": 1, "kind": "source"}), "kind": "source"},
    {"name": "a native owner in the test scope", **ex({"version": 1, "kind": "native", "scope": "test"}), "kind": "native"},
    {"name": "a native owner in the production scope", **ex({"version": 1, "kind": "native", "scope": "production"}), "kind": "native"},
    {"name": "a native owner without scope is refused and named", **ex({"version": 1, "kind": "native"}, "p:build"), "error": "Repository target execution contract refused: p:build"},
    {"name": "a native owner with an unknown scope is refused", **ex({"version": 1, "kind": "native", "scope": "all"}), "error": "Repository target execution contract refused"},
    {"name": "an unknown kind is refused", **ex({"version": 1, "kind": "shell"}, "p:x"), "error": "Repository target execution contract refused: p:x"},
    {"name": "an unversioned source is refused", **ex({"kind": "source"}), "error": "Repository target execution contract refused"},
    {"name": "an extra key is refused", **ex({"version": 1, "kind": "source", "scope": "test"}), "error": "Repository target execution contract refused"},
    {"name": "an orchestration of one child", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a", "target": "build"}]}), "kind": "orchestration"},
    {"name": "an orchestration child with a configuration", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a/b", "target": "build-x", "configuration": "release_1"}]}), "kind": "orchestration"},
    {"name": "an orchestration without children", **ex({"version": 1, "kind": "orchestration"}), "kind": "orchestration"},
    {"name": "an orchestration with empty children is refused", **ex({"version": 1, "kind": "orchestration", "children": []}), "error": "Repository target execution contract refused"},
    {"name": "duplicate children are refused", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a", "target": "t"}, {"project": "a", "target": "t"}]}), "error": "Repository target execution contract refused"},
    {"name": "a child target must start with a lowercase letter", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a", "target": "Build"}]}), "error": "Repository target execution contract refused"},
    {"name": "a child project may not contain a colon", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a:b", "target": "t"}]}), "error": "Repository target execution contract refused"},
    {"name": "a child project may not contain a space", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "a b", "target": "t"}]}), "error": "Repository target execution contract refused"},
    {"name": "65 children are refused", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "p%d" % i, "target": "t"} for i in range(65)]}), "error": "Repository target execution contract refused"},
    {"name": "64 children are accepted", **ex({"version": 1, "kind": "orchestration", "children": [{"project": "p%d" % i, "target": "t"} for i in range(64)]}), "kind": "orchestration"},
]
c = {"version": 1, "names": names, "normalize": [{"name": a, "bare": b} for a, b in normalize], "uncachedPolicy": uncached_policy,
     "matches": [{"name": a, "matches": b} for a, b in matches], "verify": [{"target": a, "verify": b} for a, b in verify],
     "classRows": rows, "classes": [{"name": a, "decision": b} for a, b in class_cases], "classRefusals": class_refusals,
     "policy": policy, "policies": policies, "outputs": outputs, "executions": executions}
json.dump(c, open(W + "corpus.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
print(len(names), len(policies), len(outputs), len(executions))
