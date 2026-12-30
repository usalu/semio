import assert from "node:assert/strict";
import {createHash} from "node:crypto";
const sha = value => createHash("sha256").update(value).digest("hex");
const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
let s=await Bun.file(path).text();
assert.equal(sha(s),"04093bc2b5db66b2a9af1d3ccd47c27b2827f32601f77217d05931577e1671b0","scope changed; refresh draft");
function edit(a,b){assert.equal(s.split(a).length,2,"draft anchor changed");s=s.replace(a,b)}
edit('import { examplesForApp, NATURAL_FILE_PORT_ID, parseSurfaceAppId,', 'import { dialectCoordinate, parseDialectCoordinate, examplesForApp, NATURAL_FILE_PORT_ID, parseSurfaceAppId,');
edit('import { boundPickedFileFlowV1,', 'import { stageOriginalNaturalFileV1, originalNaturalPrefixMatchesV1, holdOriginalNaturalFileV1, findOriginalNaturalFileV1 } from "../📥️original-natural-file/🟦️.ts";\nimport { boundPickedFileFlowV1,');
edit('    let refusal: ReturnType<typeof settledFaultNoticeV1> | null = null;', '    let refusal: ReturnType<typeof settledFaultNoticeV1> | null = null;\n    let sourceRevision: { artifactRef: string; prefix: string } | undefined;\n    let originalCandidate: { source: Blob; formatKind: string } | undefined;');
edit('      resolveOwner: async (route, picked, task) => {\n', '      resolveOwner: async (route, picked, task) => {\n        sourceRevision = route.confirmedRevision;\n');
edit('        const input = naturalFileMediaInputV1(format.formatKind);\n        if (picked.size > input.maximumBytes) {', [
'        const input = naturalFileMediaInputV1(format.formatKind);',
'        if (picked.size > input.maximumBytes && (owner.handle.openNaturalSource === undefined || picked.size > NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES)) throw new PickedFileRefusedV1("file-too-large");',
'        let source: Blob = picked;',
'        let originalEligible = false;',
'        if (sourceRevision !== undefined && owner.app.dialect !== undefined && !converted) {',
'          try {',
'            const routed = sourceRevision.artifactRef.includes("#") ? parseSurfaceAppId(sourceRevision.artifactRef).dialect : parseDialectCoordinate(sourceRevision.artifactRef);',
'            originalEligible = dialectCoordinate(routed) === dialectCoordinate(owner.app.dialect);',
'          } catch { originalEligible = false; }',
'          if (originalEligible) {',
'            const staged = await stageOriginalNaturalFileV1(picked, task.signal, task.progress);',
'            if (await originalNaturalPrefixMatchesV1(staged, sourceRevision.prefix, task.signal)) {',
'              source = staged;',
'              originalCandidate = { source, formatKind: format.formatKind };',
'            }',
'          }',
'        }',
'        if (picked.size > input.maximumBytes) {'].join("\n"));
edit('owner.handle.openNaturalSource!(owner.app.id, format, picked,', 'owner.handle.openNaturalSource!(owner.app.id, format, source,');
edit('        const bytes = await readBlobBytesBoundedV1(picked, {\n', '        const bytes = await readBlobBytesBoundedV1(source, {\n');
edit('        const archive = await owner.handle.readAppDocumentArchive?.(instanceId);\n        const excess', '        const beforeOriginal = originalCandidate === undefined ? undefined : await owner.handle.readAppDocumentIdentity(instanceId);\n        const archive = await owner.handle.readAppDocumentArchive?.(instanceId);\n        const afterOriginal = originalCandidate === undefined ? undefined : await owner.handle.readAppDocumentIdentity(instanceId);\n        const excess');
edit("        const publish = (current: () => boolean) => publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, current);","        const publish = async (heldOwner: () => boolean) => {\n          if (originalCandidate !== undefined && archive !== undefined && beforeOriginal !== undefined && afterOriginal !== undefined &&\n              beforeOriginal.parent_document_id !== null && beforeOriginal.parent_document_id === afterOriginal.parent_document_id &&\n              beforeOriginal.base_revision === afterOriginal.base_revision && beforeOriginal.app_instance_id === instanceId && afterOriginal.app_instance_id === instanceId) {\n            const entries = [...core.openDocumentSessionsRef.current.values()].filter(entry => entry.plugin === owner.handle && entry.session.instanceId === instanceId && entry.session.app.id === owner.app.id && entry.documentId === beforeOriginal.parent_document_id);\n            const current = await owner.handle.readAppDocumentIdentity(instanceId);\n            task.signal.throwIfAborted();\n            if (heldOwner() && entries.length === 1 && current.app_instance_id === instanceId && current.parent_document_id === beforeOriginal.parent_document_id && current.base_revision === beforeOriginal.base_revision &&\n                [...core.openDocumentSessionsRef.current.values()].includes(entries[0]!)) {\n              holdOriginalNaturalFileV1(entries[0]!, originalCandidate.formatKind, originalCandidate.source, encodeDocumentArchiveBytes(archive));\n            }\n          }\n          task.signal.throwIfAborted();\n          return publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, heldOwner);\n        };");
edit('        try {\n          await deliverNaturalMediaFileV1(declaration === null ? null : () =>', [
'        try {',
'          const original = attached?.kept === true ? await findOriginalNaturalFileV1(attached.entry, format.formatKind, attached.expected, task.signal, task.progress) : null;',
'          if (original !== null) {',
'            await verifyDelivery();',
'            task.signal.throwIfAborted();',
'            downloadMediaExportBlob(file, original);',
'            return;',
'          }',
'          await deliverNaturalMediaFileV1(declaration === null ? null : () =>'].join("\n"));
edit("holdOriginalNaturalFileV1, findOriginalNaturalFileV1 } from", "holdOriginalNaturalFileV1, findOriginalNaturalFileV1, forgetOriginalNaturalFileV1 } from");
edit("        const publish = async (heldOwner: () => boolean) => {\n", "        const publish = async (heldOwner: () => boolean) => {\n          let boundOriginal: OpenDocumentSession | undefined;\n          try {\n");
edit("              holdOriginalNaturalFileV1(entries[0]!, originalCandidate.formatKind, originalCandidate.source, encodeDocumentArchiveBytes(archive));", "              holdOriginalNaturalFileV1(entries[0]!, originalCandidate.formatKind, originalCandidate.source, encodeDocumentArchiveBytes(archive));\n              boundOriginal = entries[0]!;");
edit("          return publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, heldOwner);\n        };", "          const published = await publishOpenedProgram({ handle: owner.handle, app: owner.app, instanceId, label: program?.label, breadcrumb: program?.breadcrumb }, task, heldOwner);\n          if (!published && boundOriginal !== undefined) forgetOriginalNaturalFileV1(boundOriginal);\n          return published;\n          } catch (error) {\n            if (boundOriginal !== undefined) forgetOriginalNaturalFileV1(boundOriginal);\n            throw error;\n          }\n        };");
const helperPath="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📥️original-natural-file/🟦️.ts";
let helper=await Bun.file(helperPath).text();
assert.equal(sha(helper),"45ec09f620454358e15f177b72d7d1080147d68a63b2f4207fdee0cba7a055db","source helper changed; refresh draft");
const helperAnchor="/** 🟰 Checks every byte in bounded turns before an unchanged document can use its original file. */";
assert.equal(helper.split(helperAnchor).length,2,"helper anchor changed");
helper=helper.replace(helperAnchor,"/** ♻️ Releases an original when its publication does not commit. */\nexport function forgetOriginalNaturalFileV1(owner: object): void { originals.delete(owner); }\n\n"+helperAnchor);
edit("holdOriginalNaturalFileV1, findOriginalNaturalFileV1, forgetOriginalNaturalFileV1 } from", "holdOriginalNaturalFileV1, findOriginalNaturalFileV1, forgetOriginalNaturalFileV1, sameOriginalNaturalRevisionV1 } from");
edit("          if (originalCandidate !== undefined && archive !== undefined && beforeOriginal !== undefined && afterOriginal !== undefined &&\n              beforeOriginal.parent_document_id !== null && beforeOriginal.parent_document_id === afterOriginal.parent_document_id &&\n              beforeOriginal.base_revision === afterOriginal.base_revision && beforeOriginal.app_instance_id === instanceId && afterOriginal.app_instance_id === instanceId) {", "          if (originalCandidate !== undefined && archive !== undefined && beforeOriginal !== undefined && afterOriginal !== undefined) {");
edit("            if (heldOwner() && entries.length === 1 && current.app_instance_id === instanceId && current.parent_document_id === beforeOriginal.parent_document_id && current.base_revision === beforeOriginal.base_revision &&", "            if (heldOwner() && entries.length === 1 && sameOriginalNaturalRevisionV1(instanceId, beforeOriginal, afterOriginal, current) &&");
const revisionCode = "type OriginalNaturalIdentityV1 = Readonly<{ app_instance_id: number; parent_document_id: string | null; base_revision: bigint }>;\nexport function sameOriginalNaturalRevisionV1(instanceId: number, before: OriginalNaturalIdentityV1, after: OriginalNaturalIdentityV1, current: OriginalNaturalIdentityV1): boolean {\n  return before.parent_document_id !== null && [before, after, current].every(identity => identity.app_instance_id === instanceId && identity.parent_document_id === before.parent_document_id && identity.base_revision === before.base_revision);\n}\n\n";
helper=helper.replace(helperAnchor,revisionCode+helperAnchor);
new Bun.Transpiler({loader:"ts"}).transformSync(helper);
new Bun.Transpiler({loader:"tsx"}).transformSync(s);
assert.ok(s.includes("holdOriginalNaturalFileV1("));
assert.ok(s.includes("findOriginalNaturalFileV1("));
console.log(JSON.stringify({scopeDraft:sha(s),helperDraft:sha(helper),status:"held; no product write"}));

export { s, helper };
