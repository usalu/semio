"""H236: resolves the one real conflict of H92 and stage-2 on live's `test-file/⌨️command/🟦️.ts` (live judges by the checkout policy `rules`; H92 adds `--affected`). usage: resolve-command.py <live-file> <out-file> <h92|stage-2>; fails when live is not the version resolved against."""
import re,sys
live,out,which=sys.argv[1:4]
t=open(live,encoding="utf8").read()
def sub(old,new):
    global t
    assert t.count(old)==1,old[:80]
    t=t.replace(old,new)
sub('import {readCheckoutTestFilePolicyV1,readTestFileTablesV1,renderTestFilePlanV1,renderTestFileResultV1,resolveTestFilesV1,routeTestFilesV1,testFileArgumentsV1,validateTestFileDocumentV1,type TestFilePlanV1} from "../🟦️.ts";\nimport {refuseTestFileV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";',
 'import {affectedChangedFilesV1,renderAffectedRowV1,selectAffectedTestsV1,type AffectedPortsV1} from "../🎯️affected/🟦️.ts";\nimport {readCheckoutTestFilePolicyV1,readTestFileTablesV1,renderTestFilePlanV1,testFileResultV1,renderTestFileResultV1,resolveTestFilesV1,routeTestFilesV1,testFileArgumentsV1,validateTestFileDocumentV1,type TestFilePlanV1} from "../🟦️.ts";\nimport {refuseTestFileV1,testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";')
sub('run?:TestFileRunPortsV1;vitest?:','run?:TestFileRunPortsV1;affected?:AffectedPortsV1;vitest?:')
sub('Runs `repo test-file [--json] [--bail] [--dry-run] [--] <path>...`: routes','Runs `repo test-file [--json] [--bail] [--dry-run] [--affected] [--] <path>...` (also `repo test --affected <changed file>...`): with `--affected` the paths are changed files and the tests they affect are selected from the import graph and the suite tables, each selection printed as one line; routes')
m=re.search(r"rules=ports\.run\?\.policy\?\?readCheckoutTestFilePolicyV1\(root\),files=resolveTestFilesV1\(root,ports\.directory\?\?process\.cwd\(\),options\.files,rules\),tables=ports\.run\?\.tables\?\?readTestFileTablesV1\(root,rules\),(owners=await [^\n]*)\n",t)
assert m
sel="selection=selectAffectedTestsV1(root,changed,tables,rules,ports.affected)" if which=="h92" else "selection=await selectAffectedTestsV1(root,changed,tables,rules,{...ports.affected,...ports.vitest===undefined?{}:{vitest:ports.vitest}})"
new=("rules=ports.run?.policy??readCheckoutTestFilePolicyV1(root),directory=ports.directory??process.cwd(),tables=ports.run?.tables??readTestFileTablesV1(root,rules);\n"
"  let files:readonly string[];\n  if(options.affected){\n"
"   const changed=affectedChangedFilesV1(root,directory,options.files),"+sel+";\n"
"   for(const row of selection.rows)notice(renderAffectedRowV1(row,shown));\n"
"   if(!selection.tests.length){notice(testFileTextV1(shown,\"affected.none\"));write(options.json?JSON.stringify(testFileResultV1([],0,options.bail),null,2):renderTestFileResultV1(testFileResultV1([],0,options.bail),shown));return 0;}\n"
"   files=selection.tests;\n  }else files=resolveTestFilesV1(root,directory,options.files,rules);\n  const "+m.group(1)+"\n")
t=t[:m.start()]+new+t[m.end():]
open(out,"w",encoding="utf8").write(t)
