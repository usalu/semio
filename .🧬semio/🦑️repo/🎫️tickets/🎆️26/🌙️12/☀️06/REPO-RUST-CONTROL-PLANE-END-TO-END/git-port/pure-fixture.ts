import {writeFileSync} from "node:fs";
import {INDEX_BASE_V1,INDEX_PREFIX_V1,branchRefV1,gitCandidatesV1,gitPinsHashV1,gitStageRetryDelayV1,indexRealmV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts";
const out=process.argv[2]!;
const realm=[INDEX_BASE_V1,`${INDEX_PREFIX_V1}a/b.txt`,".cache/f/index",".cache/f/state.json",".cache/f/indexed/a","src/index","a.txt",INDEX_PREFIX_V1].map(path=>({path,expect:indexRealmV1(path)}));
const branches=[".git/HEAD",".git/refs/heads/main",".git/refs/heads/a/b",".git/refs/remotes/origin/main",".git/refs/tags/v1",".git/packed-refs",".git/HEADX","src/.git/HEAD"].map(path=>({path,expect:branchRefV1(path)}));
const retries=[0,1,2,3,4,5,6,10,20].map(attempts=>({attempts,expect:gitStageRetryDelayV1(attempts)}));
const environments=[
 {id:"windows",platform:"win32",environment:{PATH:"C:\\tools;C:\\bin",SEMIO_GIT:"D:\\g\\git.exe",ProgramFiles:"C:\\Program Files","ProgramFiles(x86)":"C:\\Program Files (x86)",LOCALAPPDATA:"C:\\Users\\w\\AppData\\Local"}},
 {id:"darwin",platform:"darwin",environment:{PATH:"/usr/local/sbin:/opt/x"}},
 {id:"linux-empty",platform:"linux",environment:{PATH:""}},
 {id:"linux-dup",platform:"linux",environment:{PATH:"/usr/bin:/usr/bin:/opt/y",SEMIO_GIT:"/usr/bin/git"}},
 {id:"windows-lowercase-path",platform:"win32",environment:{Path:"C:\\a\;D:\\b"}}
].map(row=>({...row,expect:gitCandidatesV1(row.environment,row.platform as NodeJS.Platform)}));
writeFileSync(out,JSON.stringify({version:1,realm,branches,retries,candidates:environments,pinsHash:gitPinsHashV1()},null,1)+"\n");
