/** 🔐️ Ownership vectors agree with an independent SQLite relation before any archive is returned. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "./🔣️schema.json";
import { readOwnedDocumentArchiveV1 } from "../🟦️.ts";
type Sample = { name:string; identities:{app_instance_id:number;parent_document_id:string|null}[]; expectedArchive:boolean;expectedReads:number;readOnly?:boolean;allowReadOnly?:boolean;fault?:boolean;expectedFault?:boolean;missingIdentity?:boolean;replaceDuringRead?:boolean;cancel?:"before-read"|"during-read";duplicate?:{samePlugin:boolean;documentId:string} };
test("document archive ownership schema", () => expect(new Ajv().compile(schema)(fixture)).toBe(true));
for (const sample of fixture.cases as Sample[]) test(sample.name, async () => {
    let reads = 0, identities = 0;
    const cancellation = new AbortController();
    if (sample.cancel === "before-read") cancellation.abort();
    const archive = { source: fixture.documentId } as unknown as Awaited<ReturnType<NonNullable<Parameters<typeof readOwnedDocumentArchiveV1>[0]["readAppDocumentArchive"]>>>;
    const fault = new Error("archive read fault");
    const sessions = new Map();
    const plugin = {
        readAppDocumentArchive: async (_instanceId:number, signal?:AbortSignal) => {
            reads++;
            if (sample.cancel === "during-read") {
                expect(signal).toBe(cancellation.signal);
                cancellation.abort();
            }
            if (sample.replaceDuringRead) sessions.set("active", {...entry});
            if (sample.fault) throw fault;
            return archive;
        },
        ...(sample.missingIdentity ? {} : { readAppDocumentIdentity:async (_instanceId:number) => sample.identities[Math.min(identities++, sample.identities.length - 1)]! }),
    };
    const entry = {documentId:fixture.documentId,session:{pluginId:"plugin",instanceId:fixture.instanceId},plugin,persistence:{writable:!sample.readOnly}};
    sessions.set("active",entry);
    if (sample.duplicate) sessions.set("other",{documentId:sample.duplicate.documentId,session:{pluginId:sample.duplicate.samePlugin?"plugin":"other",instanceId:fixture.instanceId},plugin:sample.duplicate.samePlugin?plugin:{}});
    const result = await readOwnedDocumentArchiveV1(plugin as unknown as Parameters<typeof readOwnedDocumentArchiveV1>[0],entry,"active",sessions,() => true,cancellation.signal,sample.allowReadOnly).catch((error: unknown) => error);
    expect(result).toBe(sample.expectedFault ? fault : sample.expectedArchive ? archive : null);
    expect(reads).toBe(sample.expectedReads);
    const sql = new Database(":memory:");
    try {
        const before = sample.identities[0], after = sample.identities.at(-1);
        const row = sql.query("SELECT COALESCE(? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = 0 AND ? = 0 AND ? = 0 AND ? = 0 AND (? = 0 OR ? = 1), 0) AS admitted").get(before?.app_instance_id??null,fixture.instanceId,after?.app_instance_id??null,fixture.instanceId,before?.parent_document_id??null,fixture.documentId,after?.parent_document_id??null,fixture.documentId,Number(Boolean(sample.missingIdentity)),Number(Boolean(sample.replaceDuringRead)),Number(Boolean(sample.duplicate?.samePlugin)),Number(Boolean(sample.cancel)),Number(Boolean(sample.readOnly)),Number(Boolean(sample.allowReadOnly))) as {admitted:number};
        expect(Boolean(row.admitted) && !sample.fault).toBe(sample.expectedArchive);
        expect(Boolean(row.admitted) && Boolean(sample.fault)).toBe(sample.expectedFault === true);
    } finally { sql.close(); }
});
