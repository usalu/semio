import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
const fixture = JSON.parse(readFileSync(new URL("./held-viewport-dec28.json", import.meta.url), "utf8"));

test("a held viewport replays a gesture with original coordinates into the same mounted owner", async () => {
    const { installHeldViewportInputV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🟦️.ts");
    const { createInputBarrierV1, heldQueueOfV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts");
    const { window } = new JSDOM('<div data-surface-id="sourcing-preview"><canvas></canvas><button>Cancel</button></div>');
    const previous = globalThis.Element;
    globalThis.Element = window.Element;
    const host = window.document.querySelector("div")!;
    const canvas = host.querySelector("canvas")!;
    const button = host.querySelector("button")!;
    const barrier = createInputBarrierV1();
    const held = heldQueueOfV1(barrier);
    const received: unknown[] = [];
    let cancelled = false;
    button.addEventListener("pointerdown", () => { cancelled = true; });
    for (const {type} of fixture.events) canvas.addEventListener(type, raw => {
        const event = raw as MouseEvent;
        received.push({type, x:event.clientX, y:event.clientY, shift:event.shiftKey});
    });
    const dispose = installHeldViewportInputV1(window as unknown as Window, () => host, barrier);
    const fire = (target: Element, {type, x, y, shift}, buttons: number) => {
        const event = new window.MouseEvent(type, {bubbles:true, cancelable:true, clientX:x, clientY:y, shiftKey:shift, buttons});
        Object.defineProperty(event, "pointerId", { value: 7 });
        target.dispatchEvent(event);
    };
    try {
        const first = Promise.withResolvers<void>();
        barrier.track("undo", "user", first.promise);
        fixture.events.forEach((event,index) => fire(canvas,event,index < 2 ? 1 : 0));
        fire(button,fixture.events[0],1);
        assert.equal(cancelled,true);
        assert.deepEqual(received,[]);
        first.resolve();
        await first.promise;
        held.committing.now = false;
        held.held.flush(entry => assert.equal(entry.deliver(),"used"));
        assert.deepEqual(received,fixture.events);

        const second = Promise.withResolvers<void>();
        barrier.track("undo","user",second.promise);
        fire(canvas,fixture.events[0],1);
        host.setAttribute("data-surface-id","replacement");
        second.resolve();
        await second.promise;
        held.committing.now = false;
        held.held.flush(entry => assert.equal(entry.deliver(),"gone"));
        assert.deepEqual(received,fixture.events);
    } finally { dispose(); globalThis.Element = previous; window.close(); }
});
