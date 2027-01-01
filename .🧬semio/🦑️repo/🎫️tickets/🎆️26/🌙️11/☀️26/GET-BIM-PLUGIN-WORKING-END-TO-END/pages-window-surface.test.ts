import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { Database } from "bun:sqlite";
import cases from "./pages-world-draw-identity.cases.json";
import { pagesWindowSurface, pagesWorldDrawReceipt } from "./site/window-surface.mjs";

test("the Pages smoke finds drawn canvases on direct and instance-addressed window slots", () => {
    const { document } = new JSDOM("<!doctype html>").window;
    const cases = [
        ["window:bim-edit-world", true, true],
        ['window:["instance","bim-edit-world"]', true, true],
        ['window:["instance","bim-edit-world-other"]', false, true],
        ['aside:["instance","bim-edit-world"]', false, true],
        ["window:bim-edit-world", true, false],
    ];
    for (const [surface, , drawn] of cases) {
        const node = document.createElement("section");
        node.setAttribute("data-surface-id", String(surface));
        if (drawn) {
            const canvas = document.createElement("canvas");
            canvas.setAttribute("data-world-geometry-drawn", "true");
            node.append(canvas);
        }
        document.body.append(node);
    }
    const selector = pagesWindowSurface("bim-edit-world");
    expect(Array.from(document.querySelectorAll(selector), element => element.getAttribute("data-surface-id")))
        .toEqual(cases.filter(([, matches]) => matches).map(([id]) => id));
    expect(document.querySelectorAll(selector + " canvas[data-world-geometry-drawn]")).toHaveLength(2);
});

test("World proof needs a current draw receipt for the active window and indexed authored mesh", () => {
    const { document } = new JSDOM("<!doctype html>").window;
    const window = (id: string, revision: string) => {
        const node = document.createElement("section");
        node.dataset.surfaceId = id;
        node.dataset.worldGeometryRevision = revision;
        node.dataset.meshesJson = JSON.stringify([{ id: "wall", data: { indices: [1, 0, 3] } }]);
        node.dataset.instancesJson = JSON.stringify([{ id: "real-wall", meshId: "wall" }]);
        const canvas = document.createElement("canvas");
        node.append(canvas);
        document.body.append(node);
        return { node, canvas };
    };
    const selector = pagesWindowSurface("bim-edit-world");
    const direct = window("window:bim-edit-world", "7");
    const addressed = window('window:["other-instance","bim-edit-world"]', "8");
    const unrelated = window("window:bim-view-world", "9");
    const emit = (canvas: HTMLCanvasElement, revision: string, id: string, vertices: string) => {
        canvas.dataset.worldGeometryRevision = revision;
        canvas.dataset.worldGeometryDrawn = id;
        canvas.dataset.worldGeometryMesh = "wall";
        canvas.dataset.worldGeometryVertices = vertices;
    };
    emit(direct.canvas, "6", "real-wall", "24");
    emit(addressed.canvas, "8", "fake-wall", "12");
    emit(unrelated.canvas, "9", "real-wall", "24");
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(false);
    emit(addressed.canvas, "8", "real-wall", "NaN");
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(false);
    emit(addressed.canvas, "8", "real-wall", "12");
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(addressed.node.dataset.meshesJson!.length);
    addressed.node.dataset.meshesJson = JSON.stringify([{ id: "wall", content: "scene:wall-mesh" }]);
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(addressed.node.dataset.meshesJson.length);
    addressed.node.dataset.meshesJson = JSON.stringify([{ id: "wall", data: { indices: [] } }]);
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(false);
    addressed.node.dataset.meshesJson = JSON.stringify([{ id: "wall", content: "scene:wall-mesh" }]);
    expect(pagesWorldDrawReceipt(selector, "other-mesh", document)).toBe(false);
    addressed.node.dataset.meshesJson = JSON.stringify([{ id: "wall", data: { indices: { u32: "AAAAAAEAAAACAAAA" } } }]);
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(addressed.node.dataset.meshesJson.length);
    expect(pagesWorldDrawReceipt(selector, "wall", document, true)).toBe(false);
    addressed.node.dataset.instancesJson = JSON.stringify([{ id: "wall", meshId: "wall" }, { id: "real-wall", meshId: "wall" }]);
    expect(pagesWorldDrawReceipt(selector, "wall", document, true)).toBe(false);
    emit(addressed.canvas, "8", "wall", "12");
    expect(pagesWorldDrawReceipt(selector, "wall", document, true)).toBe(addressed.node.dataset.meshesJson.length);
    addressed.node.dataset.instancesJson = "[";
    expect(pagesWorldDrawReceipt(selector, "wall", document)).toBe(false);
});

test("World draw evidence binds the requested mesh to a real unambiguous draw", () => {
    const { document } = new JSDOM("<!doctype html>").window;
    const scene = document.createElement("section"), canvas = document.createElement("canvas");
    scene.dataset.surfaceId = "window:bim-edit-world";
    scene.dataset.worldGeometryRevision = "1";
    scene.dataset.meshesJson = JSON.stringify([{id:"east",content:"east-data"},{id:"west",content:"west-data"}]);
    scene.dataset.instancesJson = JSON.stringify([{id:"east-instance",meshId:"east"},{id:"west-instance",meshId:"west"}]);
    canvas.dataset.worldGeometryRevision = "1";
    canvas.dataset.worldGeometryDrawn = "west-instance";
    canvas.dataset.worldGeometryMesh = "west";
    canvas.dataset.worldGeometryVertices = "72";
    canvas.dataset.worldGeometryDrawnIds = JSON.stringify(["west-instance"]);
    scene.append(canvas); document.body.append(scene);
    const selector = pagesWindowSurface("bim-edit-world");
    expect(pagesWorldDrawReceipt(selector, "east", document)).toBe(false);
    canvas.dataset.worldGeometryDrawnIds = JSON.stringify(["east-instance", "west-instance"]);
    expect(pagesWorldDrawReceipt(selector, "east", document)).toBe(scene.dataset.meshesJson.length);
    const serialized = Function("return (" + pagesWorldDrawReceipt.toString() + ")")();
    expect(serialized(selector, "east", document)).toBe(scene.dataset.meshesJson.length);
    scene.dataset.instancesJson = JSON.stringify([{id:"east-instance",meshId:"east",interactionId:"shared"},{id:"west-instance",meshId:"west",interactionId:"shared"}]);
    canvas.dataset.worldGeometryDrawnIds = JSON.stringify(["shared"]);
    expect(pagesWorldDrawReceipt(selector, "east", document)).toBe(false);
    canvas.dataset.worldGeometryDrawn = "east-instance";
    canvas.dataset.worldGeometryMesh = "east";
    expect(pagesWorldDrawReceipt(selector, "east", document)).toBe(scene.dataset.meshesJson.length);
    canvas.dataset.worldGeometryMesh = "west";
    expect(pagesWorldDrawReceipt(selector, "east", document)).toBe(false);
});

test("drawn interaction groups agree with SQLite ownership vectors", () => {
    using db = new Database(":memory:");
    db.exec("create table instances(id text, mesh text, target text); create table drawn(target text)");
    const add = db.query("insert into instances values (?1,?2,?3)"), mark = db.query("insert into drawn values (?1)");
    const expected = db.query("select exists(select 1 from instances i join drawn d on d.target=i.target group by i.target having sum(case when i.mesh != ?1 or (?2 and i.id != ?1) then 1 else 0 end)=0) as accepted");
    for (const row of cases) {
        db.exec("delete from instances; delete from drawn");
        for (const instance of row.instances) add.run(instance.id, instance.mesh, instance.target);
        for (const target of row.drawn) mark.run(target);
        expect(Boolean((expected.get(row.expected, Number(row.strict)) as {accepted:number}).accepted)).toBe(row.accept);
        const { document } = new JSDOM("<!doctype html>").window;
        const scene = document.createElement("section"), canvas = document.createElement("canvas");
        scene.dataset.surfaceId = "window:bim-edit-world";
        scene.dataset.worldGeometryRevision = canvas.dataset.worldGeometryRevision = "1";
        scene.dataset.meshesJson = JSON.stringify([{id:row.expected,content:"asset"}]);
        scene.dataset.instancesJson = JSON.stringify(row.instances.map(instance => ({id:instance.id,meshId:instance.mesh,interactionId:instance.target})));
        canvas.dataset.worldGeometryDrawn = "unrelated";
        canvas.dataset.worldGeometryMesh = "unrelated";
        canvas.dataset.worldGeometryVertices = "1";
        canvas.dataset.worldGeometryDrawnIds = JSON.stringify(row.drawn);
        scene.append(canvas); document.body.append(scene);
        expect(Boolean(pagesWorldDrawReceipt(pagesWindowSurface("bim-edit-world"), row.expected, document, row.strict))).toBe(row.accept);
    }
});
