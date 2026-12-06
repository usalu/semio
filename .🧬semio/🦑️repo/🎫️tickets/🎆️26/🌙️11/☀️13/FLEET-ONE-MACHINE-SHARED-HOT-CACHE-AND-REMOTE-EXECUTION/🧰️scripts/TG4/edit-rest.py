"""Edits the TG4 stage copies of the baseline docstrings, the typecheck ledger writer and the gates. Writes only stage tree files."""
import os
R="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
def edit(path,pairs):
    p=R+path;assert os.path.realpath(p).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
    s=open(p,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(path,a[:80]);s=s.replace(a,b)
    open(p,"w",encoding="utf8").write(s)
edit("📒️baseline/🟦️.ts",[
('Every refused or unverified file carries a bilingual suffix naming why. */','Every refused or unverified file carries a bilingual suffix naming why. With `repeat`, a test that is red with the stage and green on the live tree is repeated on both sides in the same `placement` (see `settleFlakesV1`) before it counts as caused, so a flaky test never refuses a stage. */'),
('A file without a known verdict runs once on an idle fleet worker (`remote` with no delta, the plain checkout test of the live replica), else here on the live tree;','A file without a known verdict runs in the placement the stage side ran in (`request.placement`: `local` runs here on the live tree through the same runner and state as the stage run, never on a fleet worker, so both sides see one environment; `fleet` or none runs once on an idle fleet worker, `remote` with no delta, the plain checkout test of the live replica, else here); a stored verdict answers only a request of its own placement;'),
])
edit("📒️baseline/🔬️typecheck/🟦️.ts",[
('const ledger:LandBaselineLedgerV1={version:1,at:now,reds:previous?.reds??[],typecheck};','const ledger:LandBaselineLedgerV1={version:1,at:now,reds:previous?.reds??[],typecheck,...previous?.flaky===undefined?{}:{flaky:previous.flaky}};'),
])
edit("🔬️gates/🟦️.ts",[
('import {landBaselineSplitV1,type LandBaselineHostV1,type LandBaselinePortV1} from "../📒️baseline/🟦️.ts";','import {landBaselineFlakyKnownV1,landBaselineFlakyRecordV1,landBaselineSplitV1,type LandBaselineHostV1,type LandBaselinePortV1} from "../📒️baseline/🟦️.ts";'),
('port:ports.baseline,language,notice,retry:async files=>','port:ports.baseline,language,notice,placement:outcome.ran?.kind??"local",repeat:async files=>{const again=await (ports.tests??landTestsV1)({overlay:input.overlay,state,files,signal:ports.signal,language,notice}),rows=[...again.failures??[],...again.notVerified??[],...again.expired??[]];return new Map(files.map(file=>{const failed=again.failures?.find(row=>row.file===file&&row.names.length>0);return [file,failed!==undefined?new Set(failed.names):again.passed||(rows.length>0&&!rows.some(row=>row.file===file))?new Set<string>():undefined] as const;}));},known:file=>landBaselineFlakyKnownV1(input.root,file,Date.now()),record:rows=>landBaselineFlakyRecordV1(input.root,rows,Date.now()),retry:async files=>'),
])
print("ok")
