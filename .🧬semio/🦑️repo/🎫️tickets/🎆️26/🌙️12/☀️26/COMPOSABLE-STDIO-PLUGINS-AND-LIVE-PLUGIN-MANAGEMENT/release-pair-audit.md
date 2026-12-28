# Stdio release pair audit

Observed 2026-12-26 against the live tree; descriptor run 23600 was not restarted. The authored roster contains the router and twelve extensions. Eleven have both component/🔣️.json and component/🛂️.descriptor.semio; video and documents have neither. Presence alone does not establish that the eleven pairs agree or are current.

The router semantic descriptor still declares 35 native artifact kinds. Family builders now register owner-specific native factories: bim 1 source extension call, office 3, pdf 1, binary 2, text 4, mesh 5, image 6, cad 3, media 2, documents 3 and video 2. Their checked-in semantic descriptors, where present, report zero artifactKinds. The source-call counts are not counts of emitted kinds. The media source advertises only the stdio tag and four audio editor/viewer contributions; its semantic descriptor still advertises stdio and video and eight apps. The PDF semantic descriptor has no tags while its builder assigns stdio. Video and documents have no pair at all. These observations disprove complete coverage of the current authored generation; no newly valid pair was established.

Most semantic JSON files have mtime 18:45 UTC December 26 while their packed companions are dated December 20 (media December 23); PDF JSON and packed companion are December 20. Timestamps alone do not prove semantic mismatch. Packed bytes were not decoded or verified in this read-only audit, so pair correspondence remains unproven.

The earlier descriptor-route-audit.md identifies the supported repo components describe route as building and emitting/publishing together; repo cargo build alone does not publish. No newly built component binary was established during this audit, so no publication shortcut was invoked. The existing run is allowed to continue.

## Recheck from the current tree

After the base guest reduction and staged replacement changes, all 13 owner paths were checked again. Eleven existing pairs still have the earlier JSON and packed timestamps. The base JSON still declares 35 native kinds and the split JSONs declare none. The PDF descriptor still lacks the authored stdio tag, and the media descriptor still carries the video tag now assigned to stdio-video. Both documents and video still lack both pair files. The current artifacts therefore do not establish the requested release.

No descriptors were synthesized from the stale artifacts. The original managed generation job remains active, and compilation and partition recovery continue through their own managed handles.

## Production decoder baseline before regenerated publication

The managed read-only verifier exercised the repository’s real semantic descriptor decoder against the current tree. Ten existing pairs fail canonical JSON/pack equality. The PDF pair fails current app-channel protocol admission. Video and documents have no pair. All 13 owners therefore fail the release check. The managed descriptor rerun was admitted and is scanning owners. No files were synthesized from stale output.

The later baseline recheck still refused all thirteen stdio pairs across semantic disagreement, an unsupported PDF channel and absent Video/Documents JSON. All twelve non-stdio 3D pairs and Animate still failed their production pair decoder. The replacement managed publisher was still in host admission during this check.
