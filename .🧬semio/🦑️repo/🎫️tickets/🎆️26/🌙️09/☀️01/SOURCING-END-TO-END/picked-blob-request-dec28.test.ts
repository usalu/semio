import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
import { PNG } from "pngjs";
import { readSelectedFilesBoundedV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { awaitImportPickTerminalV1, importOpenedFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { memoryMediaStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./picked-blob-request-dec28.json", import.meta.url), "utf8"));
const image = new PNG({ width: fixture.width, height: fixture.height });
image.data.set(fixture.color);
const bytes = PNG.sync.write(image);
const digest = createHash("sha256").update(bytes).digest("hex");
const file = new File([bytes], fixture.name, {type: fixture.mediaType});
const limit = bytes.byteLength;

test("blob reads return a digest-addressed local media receipt and preserve bytes", async () => {
    const mediaStore = memoryMediaStore();
    const progress: [number, number][] = [];
    const result = await readSelectedFilesBoundedV1([file], "blob", limit, {
        signal: new AbortController().signal, mediaStore, progress: (done, total) => progress.push([done, total]),
    });
    assert.equal(result[0].name, fixture.name);
    assert.deepEqual(JSON.parse(result[0].contents), {uri: `blob:${digest}`, mediaType: fixture.mediaType, byteLength: limit, sha256: digest, pixels: {width: fixture.width, height: fixture.height}});
    const manifest = await mediaStore.manifest(digest);
    assert.ok(manifest);
    const restored = await mediaStore.blob(manifest);
    assert.deepEqual(Buffer.from(await restored.arrayBuffer()), bytes);
    assert.deepEqual(progress.at(-1), [limit, limit]);
});

test("blob preflight refuses an oversized second file before publishing the first", async () => {
    const mediaStore = memoryMediaStore();
    const oversized = new File([bytes, Uint8Array.of(0)], fixture.name, {type: fixture.mediaType});
    await assert.rejects(readSelectedFilesBoundedV1([file, oversized], "blob", limit, {
        signal: new AbortController().signal, mediaStore, progress: () => assert.fail("preflight cannot read"),
    }), { name: "FileOpenSizeRefusalV1" });
    assert.equal(await mediaStore.manifest(digest), undefined);
});

test("blob cancellation before completion never returns or publishes a receipt", async () => {
    const mediaStore = memoryMediaStore();
    const abort = new AbortController();
    await assert.rejects(readSelectedFilesBoundedV1([file], "blob", limit, {
        signal: abort.signal, mediaStore, progress: (done) => { if (done > 0) abort.abort(); },
    }), { name: "AbortError" });
    assert.equal(await mediaStore.manifest(digest), undefined);
});

test("the normal host handoff delivers only the stored receipt to the captured stock object", async () => {
    const mediaStore = memoryMediaStore();
    const signal = new AbortController().signal;
    const opened = await readSelectedFilesBoundedV1([file], "blob", limit, { signal, mediaStore, progress: () => {} });
    const commands: { action: string; args: Record<string, unknown> | undefined }[] = [];
    const retained = { objectId: "wood-columns-oak-pole-reclaimed" };
    const status = await importOpenedFilesV1({ actions: [] }, opened, "importAttachment", false,
        async (action, args) => { commands.push({ action, args }); }, signal, undefined, retained);
    assert.equal(status, "done");
    assert.equal(commands.length, 1);
    assert.deepEqual(commands[0], { action: "importAttachment", args: {
        ...retained, name: fixture.name, payload: opened[0].contents, chunk: 0, chunkCount: 1,
    }});
});

test("picked media only publishes after the exact live document accepts its attachment", async () => {
    const { pickedMediaPublicationV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📮️picked-media-publication/🟦️.ts");
    const opened = await readSelectedFilesBoundedV1([file], "blob", limit, {
        signal: new AbortController().signal, mediaStore: memoryMediaStore(), progress: () => {},
    });
    const first = {spaceId: "space", documentId: "original"};
    for (const row of fixture.publication) {
        const abort = new AbortController();
        const sent: unknown[] = [];
        let owner = first;
        const publish = pickedMediaPublicationV1(() => owner, () => true, abort.signal, (...args: unknown[]) => sent.push(args));
        const { promise, resolve } = Promise.withResolvers<boolean>();
        const pending = publish({ name: fixture.name, payload: opened[0].contents, chunk: 0, chunkCount: 1 }, promise);
        assert.equal(sent.length, 0);
        if (!row.current) owner = {spaceId: "space", documentId: "replacement"};
        if (row.cancelled) abort.abort();
        resolve(row.settled);
        await pending;
        assert.deepEqual(sent, row.expected ? [[first, digest, fixture.name]] : []);
    }
});

test("an unconfirmed attachment cancels its watched operation and releases the hold", async () => {
    const states: string[] = [];
    await assert.rejects(awaitImportPickTerminalV1(
        () => () => states.push("unwatched"),
        () => true,
        () => states.push("cancelled"),
        undefined,
        () => states.push("reported"),
        10,
    ), /terminal-timeout/u);
    assert.deepEqual(states, ["reported", "cancelled", "unwatched"]);
});
