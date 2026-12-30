"""🔍️ Verifies descriptor, catalog and Pages snapshot ordering against the neutral contract."""
import json
from pathlib import Path

root = Path(__file__).parent
case = json.loads((root / "pages-catalog.json").read_text())
source = (root / "publish-pages.ts").read_text()
assert case["script"] == ["describe-receipt", "descriptor-pair", "catalog-generation", "catalog-admission", "standalone-snapshot"]
assert case["resume"] == ["describe-receipt", "descriptor-pair", "cohort-export"]
receipt = source.index('assert.equal(receipt.exitCode, 0')
pair = source.index('const liveDescriptor = verifySemanticDescriptorPairBytesV1')
standalone = source.index('const expected = resumeCohort ?? await buildStandalone()')
gate = source.find('if (!resumeCohort) {', pair)
assert gate > pair, "new builds need live catalog preparation"
gate_close = source.index('\n}', gate)
generation = source.index('await repo(["--tool=semio", "run", "' + case["target"] + '"', gate)
admission = source.index('resolveProjectedPluginIdsV1("' + case["variant"] + '"', gate)
assert receipt < pair < gate < generation < admission < gate_close < standalone
assert source.index('await release("release-export"') > standalone
for setting in case["isolatedEnvironment"]:
    assert 0 < source.find("delete environment." + setting + ";") < receipt, setting
print("Catalog preparation after descriptor admission and before new Pages snapshot verified.")
