import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join, resolve } from "node:path";
import { bimCombinedScheduleReviewPinV1, bimFinalSourceNamesV1, selectBimFinalSourceV1 } from "./bim-final-source.ts";
import vectors from "./bim-final-source.vectors.json";

test("final source selection binds release receipts by hash and ignores partial checkpoints", async () => {
    const root = join(import.meta.dirname, "🗑️generated");
    const [selected, successor] = bimFinalSourceNamesV1.map(name => join(root, name));
    const controller = new AbortController();
    using db = new Database(":memory:");
    const oracle = db.query("SELECT CASE WHEN ?1 = ?3 THEN 'selected' WHEN ?2 = ?3 THEN 'successor' END AS slot");
    for (const vector of vectors) {
        expect((oracle.get(vector.selected, vector.successor, vector.requested) as { slot: string | null }).slot).toEqual(vector.expected);
        const reads: string[] = [];
        const files = new Map([[selected, vector.selected], [successor, vector.successor]]);
        const receipt = selectBimFinalSourceV1(root, Bun.SHA256.hash(vector.requested, "hex"), controller.signal, async path => {
            reads.push(path);
            const value = files.get(path);
            return value == null ? undefined : Buffer.from(value);
        });
        if (vector.expected === null) await expect(receipt).rejects.toThrow("No final BIM source receipt matches");
        else {
            const result = await receipt;
            expect(result.path).toEqual(vector.expected === "selected" ? selected : successor);
            expect(result.profile).toEqual(vector.expected === "selected" ? "standard" : "schedule-outline");
            expect(result.bytes.toString()).toBe(vector.requested);
        }
        if (vector.expected === "selected") expect(reads).toEqual([selected]);
    }
    controller.abort(Error("cancelled"));
    await expect(selectBimFinalSourceV1(root, "1".repeat(64), controller.signal, async () => {
        throw Error("read started");
    })).rejects.toThrow("cancelled");
});

test("the independent IFC geometry receipt uses the standard browser suite without replacing another release", async () => {
    const root = resolve(import.meta.dir, "🗑️generated");
    const independent = join(root, "bim-candidate-source-ifc-geometry-release.json");
    const live = Buffer.from("pinned r09 receipt"), corrected = Buffer.from("pinned independent IFC receipt");
    const files = new Map([
        [join(root, "bim-candidate-source-release.json"), live],
        [independent, corrected],
        [join(root, "bim-candidate-source-ifc-geometry-outline.json"), Buffer.from("unsealed intermediate")],
    ]);
    const read = async (path: string) => files.get(path);
    const signal = new AbortController().signal;
    const select = (bytes: Uint8Array) => selectBimFinalSourceV1(root, Bun.SHA256.hash(bytes, "hex"), signal, read);
    expect((await select(live)).path).toBe(join(root, "bim-candidate-source-release.json"));
    const selected = await select(corrected);
    expect(selected.path).toBe(independent);
    expect(selected.profile).toBe("standard");
    await expect(select(files.get(join(root, "bim-candidate-source-ifc-geometry-outline.json"))!))
        .rejects.toThrow("No final BIM source receipt matches");
});


test("combined Schedule source requires explicit intent and exact reviewed ancestry", async () => {
    const root = resolve(import.meta.dir, "🗑️generated"), signal = new AbortController().signal;
    const combined = join(root, "bim-candidate-source-lturn-route-schedule-release.json");
    const outline = join(root, "bim-candidate-source-lturn-route-schedule-outline.json");
    const legacy = join(root, "bim-candidate-source-release.json"), d = (c: string) => c.repeat(64);
    const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
    const parent = {schema:"semio.bim.candidate-source/v1",digest:d("1"),sourceCut:d("2"),closure:d("3"),reportPin:d("4"),reviewPin:d("5"),followups:[d("6")],sourceLayer:{reviewReceipt:bimCombinedScheduleReviewPinV1}};
    const parentBytes=Buffer.from(JSON.stringify(parent));
    const final = {...parent,digest:d("7"),followups:[...parent.followups,d("8")],sourceLayer:{parentReceipt:sha(parentBytes),parentDigest:parent.digest,reviewReceipt:"10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b",receipt:d("8"),closure:d("9")}};
    const bytes=Buffer.from(JSON.stringify(final)), pin=sha(bytes), reads: string[]=[];
    const read=async(path:string)=>{reads.push(path);return path===combined||path===legacy?bytes:path===outline?parentBytes:undefined};
    expect((await selectBimFinalSourceV1(root,pin,signal,read)).path).toBe(legacy);
    reads.length=0;
    const selected=await selectBimFinalSourceV1(root,pin,signal,read,{intent:"lturn-route-schedule"});
    expect(selected.path).toBe(combined);expect(selected.profile).toBe("schedule-outline");expect(reads).toEqual([combined,outline]);
    await expect(selectBimFinalSourceV1(root,d("a"),signal,read,{intent:"lturn-route-schedule"})).rejects.toThrow("No final BIM source");
    await expect(selectBimFinalSourceV1(root,pin,signal,async p=>p===combined?bytes:undefined,{intent:"lturn-route-schedule"})).rejects.toThrow();
    const forged=Buffer.from(JSON.stringify({...final,sourceLayer:{...final.sourceLayer,reviewReceipt:d("a")}}));
    await expect(selectBimFinalSourceV1(root,sha(forged),signal,async p=>p===combined?forged:p===outline?parentBytes:undefined,{intent:"lturn-route-schedule"})).rejects.toThrow();
    await expect(selectBimFinalSourceV1(root,pin,signal,async p=>p===combined?bytes:undefined)).rejects.toThrow("No final BIM source");
    const wrongParent=Buffer.from(JSON.stringify({...parent,sourceLayer:{reviewReceipt:d("b")}}));
    const linkedForgery=Buffer.from(JSON.stringify({...final,sourceLayer:{...final.sourceLayer,parentReceipt:sha(wrongParent)}}));
    await expect(selectBimFinalSourceV1(root,sha(linkedForgery),signal,async p=>p===combined?linkedForgery:p===outline?wrongParent:undefined,{intent:"lturn-route-schedule"})).rejects.toThrow();
    await expect(selectBimFinalSourceV1(root,pin,signal,read,{intent:"unknown"} as never)).rejects.toThrow();
});
