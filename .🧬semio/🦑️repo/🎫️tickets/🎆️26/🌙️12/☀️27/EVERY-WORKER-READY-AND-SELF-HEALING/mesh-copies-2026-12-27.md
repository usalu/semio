# 🕸️ The workers' own copies of the mesh program

Read once per machine on 27 December 2026 from 20:32 CET, one after another, `read` below the worktree. 14 files: the program, its schema and what the installer copies. **This shows what the healer copies, not what is installed.** A machine with a higher number installed, like the hub (40), does not show here.

| Worker | Same as live | Version in the text | Different or missing |
|---|---|---|---|
| g1-m01 | yes | 39 |  |
| g1-m02 | yes | 39 |  |
| g1-m03 | yes | 39 |  |
| g1-m05 | 12 of 14 | 39 | 🟨️.mjs (825c2bd2, sent 22. 05:45 by g1-server); 🧬️schema/🔣️.json (ae3cd115, sent 22. 05:45 by g1-server) |
| g1-m06 | yes | 39 |  |
| g1-m07 | yes | 39 |  |
| g1-m08 | yes | 39 |  |
| g1-m10 | yes | 39 |  |
| g1-m11 | yes | 39 |  |
| g1-m12 | 12 of 14 | 39 | 🟨️.mjs (825c2bd2, sent 22. 05:45 by g1-server); 🧬️schema/🔣️.json (ae3cd115, sent 22. 05:45 by g1-server) |
| g1-m14 | yes | 39 |  |
| g1-m15 | yes | 39 |  |
| g1-m16 | yes | 39 |  |
| g1-m17 | yes | 39 |  |
| g1-m18 | yes | 39 |  |
| g1-m20 | yes | 39 |  |
| g1-m21 | yes | 39 |  |
| g1-m22 | yes | 39 |  |

Differences start with `-` for live and `+` for the worker; lines are cut at 300 characters. Whole texts: `~/.local/share/semio/mesh-copies-2026-12-27/`.

## g1-m05: `🟨️.mjs`

```diff
--- live
+++ g1-m05
@@ -1240,20 +1239,0 @@
-/** 🧾️ Removes the evidence of held changes that the engine set aside (`heldEvidence.file` in the replica folder of the checkout) once a marker beside it (`{version: 1, sha256, date}`, written by whoever evaluated it) has named exactly this content for `heldEvidence.ageMilliseconds`; without such a
-export function meshRemoveHeldEvidenceV1(directory,worktree,nowMs,policy=meshPolicyV1.disk){
- if(typeof worktree!=="string")return {bytes:0,files:0};
- const held=policy.heldEvidence,folder=join(worktree,".cache",held.directory),file=join(folder,held.file),marker=readJson(join(folder,held.marker)),age=nowMs-Date.parse(marker?.date);
- if(marker?.version!==1||typeof marker.sha256!=="string"||!(age>=held.ageMilliseconds))return {bytes:0,files:0};
- let handle,bytes=0;
- try{
-  const info=lstatSync(file);if(!info.isFile())return {bytes:0,files:0};
-  const hash=createHash("sha256"),buffer=Buffer.alloc(1<<20);handle=openSync(file,fsConstants.O_RDONLY);
-  for(let read;(read=readSync(handle,buffer,0,buffer.length,null))>0;)hash.update(buffer.subarray(0,read));
-  if(hash.digest("hex")!==marker.sha256)return {bytes:0,files:0};
-  bytes=info.blocks===undefined?info.size:info.blocks*512;rmSync(file,{force:true});
- }catch{return {bytes:0,files:0};}finally{if(handle!==undefined)closeSync(handle);}
- appendLine(join(directory,"collect.jsonl"),{atMs:Date.now(),name:"held-evidence",state:"removed",path:held.file,bytes,...meshNoticeV1("mesh.held-evidence-removed",{size:`${Math.round(bytes/2**20)} MiB`,days:String(Math.floor(age/86_400_000))})});
- return {bytes,files:1};
-}
-
-/** 🐣️ The partitions below a build cache root that the retained births step may remove (`retainedNamePattern`): the census counts only these, so the live partitions and their images are not counted a second time under this name. */
-const meshRetainedBirthsV1=root=>{try{return readdirSync(root,{withFileTypes:true}).filter(item=>item.isDirectory()&&new RegExp(meshPolicyV1.disk.retainedNamePattern,"u").test(item.name)).map(item=>join(root,item.name));}catch{return [];}};
-
@@ -1266 +1246 @@
-  const deadline=Date.now()+left/(plan.length-index),sizes=(category.mode==="births"?category.roots.flatMap(meshRetainedBirthsV1):category.roots).map(root=>meshTreeSizeV1(root,deadline,category.skip));
+  const deadline=Date.now()+left/(plan.length-index),sizes=category.roots.map(root=>meshTreeSizeV1(root,deadline,category.skip));
@@ -1570 +1549,0 @@
- if(imagePorts.only===undefined)meshRemoveHeldEvidenceV1(directory,readJson(join(entry,"entry.json"))?.worktree,nowMs,policy);
```

## g1-m05: `🧬️schema/🔣️.json`

```diff
--- live
+++ g1-m05
@@ -354,6 +353,0 @@
-     "heldEvidence": {
-      "directory": "f",
-      "file": "held-stale.evidence.jsonl",
-      "marker": "held-stale.evidence.done",
-      "ageMilliseconds": 604800000
-     },
@@ -781 +775 @@
-     "storeDeadlineMilliseconds": 700, "storeClosedMilliseconds": 60000, "closedFile": [".cache", "f", "remote-cache-client", "store-closed.json"], "machineFile": [".cache", "f", "machine.json"], "rosterDirectory": ["v1", "fleet", "mesh", "roster"],
+     "machineFile": [".cache", "f", "machine.json"], "rosterDirectory": ["v1", "fleet", "mesh", "roster"],
@@ -2233 +2226,0 @@
-    "mesh.ensure-store-silent": {"en": "The shared fleet store does not answer. Work goes on locally.", "de": "Der gemeinsame Flottenspeicher antwortet nicht. Die Arbeit geht lokal weiter."},
@@ -2378 +2370,0 @@
-    "mesh.held-evidence-removed": {"en": "Removed the evaluated held-change evidence: {size} freed; its marker named this content {days} days ago.", "de": "Ausgewerteten Beleg zurückgehaltener Änderungen entfernt: {size} freigegeben; sein Vermerk nannte diesen Inhalt vor {days} Tagen."},
@@ -3449,4 +3441 @@
-    "enrolmentFlight": {"type": "object", "additionalProperties": false, "required": ["enrolWhileHeld", "enrolAfterRelease", "enrolWithBlockedStamp"], "properties": {"enrolWhileHeld": {"type": "boolean"}, "enrolAfterRelease": {"type": "boolean"}, "enrolWithBlockedStamp": {"type": "boolean"}}},
-    "snapshotWindow": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "times", "limit", "expected"], "properties": {"name": {"type": "string"}, "times": {"type": "array", "items": {"type": "integer", "minimum": 0}}, "limit": {"type": "integer", "min
-    "fileBudget": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "bytes", "limit", "accepted", "read"], "properties": {"name": {"type": "string"}, "bytes": {"type": "string"}, "limit": {"type": "integer", "minimum": 0}, "accepted": {"type": "boolea
-    "decision": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "facts", "expected"], "properties": {"retryProbe": {"type": "boolean"}, "name": {"type": "string"}, "facts": {"type": "object"}, "expected": {"enum": ["unknown", "ready", "recent", "run
+    "decision": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "facts", "expected"], "properties": {"name": {"type": "string"}, "facts": {"type": "object"}, "expected": {"enum": ["unknown", "ready", "recent", "running", "run"]}}}},
```

## g1-m12: `🟨️.mjs`

```diff
--- live
+++ g1-m12
@@ -1240,20 +1239,0 @@
-/** 🧾️ Removes the evidence of held changes that the engine set aside (`heldEvidence.file` in the replica folder of the checkout) once a marker beside it (`{version: 1, sha256, date}`, written by whoever evaluated it) has named exactly this content for `heldEvidence.ageMilliseconds`; without such a
-export function meshRemoveHeldEvidenceV1(directory,worktree,nowMs,policy=meshPolicyV1.disk){
- if(typeof worktree!=="string")return {bytes:0,files:0};
- const held=policy.heldEvidence,folder=join(worktree,".cache",held.directory),file=join(folder,held.file),marker=readJson(join(folder,held.marker)),age=nowMs-Date.parse(marker?.date);
- if(marker?.version!==1||typeof marker.sha256!=="string"||!(age>=held.ageMilliseconds))return {bytes:0,files:0};
- let handle,bytes=0;
- try{
-  const info=lstatSync(file);if(!info.isFile())return {bytes:0,files:0};
-  const hash=createHash("sha256"),buffer=Buffer.alloc(1<<20);handle=openSync(file,fsConstants.O_RDONLY);
-  for(let read;(read=readSync(handle,buffer,0,buffer.length,null))>0;)hash.update(buffer.subarray(0,read));
-  if(hash.digest("hex")!==marker.sha256)return {bytes:0,files:0};
-  bytes=info.blocks===undefined?info.size:info.blocks*512;rmSync(file,{force:true});
- }catch{return {bytes:0,files:0};}finally{if(handle!==undefined)closeSync(handle);}
- appendLine(join(directory,"collect.jsonl"),{atMs:Date.now(),name:"held-evidence",state:"removed",path:held.file,bytes,...meshNoticeV1("mesh.held-evidence-removed",{size:`${Math.round(bytes/2**20)} MiB`,days:String(Math.floor(age/86_400_000))})});
- return {bytes,files:1};
-}
-
-/** 🐣️ The partitions below a build cache root that the retained births step may remove (`retainedNamePattern`): the census counts only these, so the live partitions and their images are not counted a second time under this name. */
-const meshRetainedBirthsV1=root=>{try{return readdirSync(root,{withFileTypes:true}).filter(item=>item.isDirectory()&&new RegExp(meshPolicyV1.disk.retainedNamePattern,"u").test(item.name)).map(item=>join(root,item.name));}catch{return [];}};
-
@@ -1266 +1246 @@
-  const deadline=Date.now()+left/(plan.length-index),sizes=(category.mode==="births"?category.roots.flatMap(meshRetainedBirthsV1):category.roots).map(root=>meshTreeSizeV1(root,deadline,category.skip));
+  const deadline=Date.now()+left/(plan.length-index),sizes=category.roots.map(root=>meshTreeSizeV1(root,deadline,category.skip));
@@ -1570 +1549,0 @@
- if(imagePorts.only===undefined)meshRemoveHeldEvidenceV1(directory,readJson(join(entry,"entry.json"))?.worktree,nowMs,policy);
```

## g1-m12: `🧬️schema/🔣️.json`

```diff
--- live
+++ g1-m12
@@ -354,6 +353,0 @@
-     "heldEvidence": {
-      "directory": "f",
-      "file": "held-stale.evidence.jsonl",
-      "marker": "held-stale.evidence.done",
-      "ageMilliseconds": 604800000
-     },
@@ -781 +775 @@
-     "storeDeadlineMilliseconds": 700, "storeClosedMilliseconds": 60000, "closedFile": [".cache", "f", "remote-cache-client", "store-closed.json"], "machineFile": [".cache", "f", "machine.json"], "rosterDirectory": ["v1", "fleet", "mesh", "roster"],
+     "machineFile": [".cache", "f", "machine.json"], "rosterDirectory": ["v1", "fleet", "mesh", "roster"],
@@ -2233 +2226,0 @@
-    "mesh.ensure-store-silent": {"en": "The shared fleet store does not answer. Work goes on locally.", "de": "Der gemeinsame Flottenspeicher antwortet nicht. Die Arbeit geht lokal weiter."},
@@ -2378 +2370,0 @@
-    "mesh.held-evidence-removed": {"en": "Removed the evaluated held-change evidence: {size} freed; its marker named this content {days} days ago.", "de": "Ausgewerteten Beleg zurückgehaltener Änderungen entfernt: {size} freigegeben; sein Vermerk nannte diesen Inhalt vor {days} Tagen."},
@@ -3449,4 +3441 @@
-    "enrolmentFlight": {"type": "object", "additionalProperties": false, "required": ["enrolWhileHeld", "enrolAfterRelease", "enrolWithBlockedStamp"], "properties": {"enrolWhileHeld": {"type": "boolean"}, "enrolAfterRelease": {"type": "boolean"}, "enrolWithBlockedStamp": {"type": "boolean"}}},
-    "snapshotWindow": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "times", "limit", "expected"], "properties": {"name": {"type": "string"}, "times": {"type": "array", "items": {"type": "integer", "minimum": 0}}, "limit": {"type": "integer", "min
-    "fileBudget": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "bytes", "limit", "accepted", "read"], "properties": {"name": {"type": "string"}, "bytes": {"type": "string"}, "limit": {"type": "integer", "minimum": 0}, "accepted": {"type": "boolea
-    "decision": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "facts", "expected"], "properties": {"retryProbe": {"type": "boolean"}, "name": {"type": "string"}, "facts": {"type": "object"}, "expected": {"enum": ["unknown", "ready", "recent", "run
+    "decision": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "facts", "expected"], "properties": {"name": {"type": "string"}, "facts": {"type": "object"}, "expected": {"enum": ["unknown", "ready", "recent", "running", "run"]}}}},
```
