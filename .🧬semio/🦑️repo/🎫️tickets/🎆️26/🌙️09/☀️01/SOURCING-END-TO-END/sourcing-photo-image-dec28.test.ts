import { File } from "node:buffer";
import { createElement } from "react";
import { afterEach, expect, test } from "vitest";
import { cleanup, render, waitFor } from "@semio-tech/ui-react/test";
import { ImageView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🔤️display-views/🟦️.tsx";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { MediaResolverProvider } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🫙️MediaUrl/🟦️.tsx";
import { createMediaResolver } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🔍️resolver/🟦️.ts";
import { ingestMedia, memoryMediaStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🟦️.ts";
import { photoUploadFixture } from "./pages-photo-upload-sample.mjs";

afterEach(cleanup);

test("a retained photo image uses device media and retires it before changing document scope", async () => {
    const sample = photoUploadFixture();
    const store = memoryMediaStore();
    const file = new File([new Uint8Array(sample.bytes)],sample.name,{type:sample.mediaType});
    await ingestMedia(file,store,{signal:new AbortController().signal});
    const oldUrl = new URL("/old.png","https://example.test/").href;
    const revoked: string[] = [];
    const first = createMediaResolver({store, createUrl:()=>oldUrl, revokeUrl:url=>revoked.push(url)});
    const second = createMediaResolver({store:memoryMediaStore(),later:()=>()=>{}});
    const uri = "blob:" + sample.sha256;
    const record = {id: 1,key:"sourcing-photo-preview",component:{type:"image",src:uri,alt:sample.name}} as Parameters<typeof ImageView>[0]["record"];
    const document = new UiDocumentStore("sourcing.preview");
    const image = (scope: typeof first) => createElement(MediaResolverProvider,{value:scope},createElement(ImageView,{record,store:document}));
    const view = render(image(first));
    await waitFor(() => expect(view.getByRole("img",{name:sample.name}).getAttribute("src")).toBe(oldUrl));
    view.rerender(image(second));
    expect(view.queryByRole("img",{name:sample.name})).toBeNull();
    expect(view.getByRole("status")).toBeTruthy();
    await waitFor(() => expect(revoked).toEqual([oldUrl]));
});
