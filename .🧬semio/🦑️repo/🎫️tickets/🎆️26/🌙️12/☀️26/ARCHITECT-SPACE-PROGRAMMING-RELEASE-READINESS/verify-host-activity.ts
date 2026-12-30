/** ⏳ Checks the shared progress and recovery controls with a real React render. */
import assert from "node:assert/strict";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { HostActivity } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx";

const run = () => undefined;
const render = (props: React.ComponentProps<typeof HostActivity>) => renderToStaticMarkup(React.createElement(HostActivity, props));
const pending = render({ message: "Vorschau lädt", progress: { label: "Fortschritt", value: 2, max: 5 }, action: { label: "Abbrechen", run } });
assert.match(pending, /role="status"[^>]*>[\s\S]*Vorschau lädt/u);
assert.match(pending, /<progress[^>]*aria-label="Fortschritt"[^>]*value="2"[^>]*max="5"/u);
assert.match(pending, /<button[^>]*type="button"[^>]*>Abbrechen<\/button>/u);
const unknown = render({ message: "Loading", progress: { label: "Upload progress" } });
assert.match(unknown, /<progress[^>]*aria-label="Upload progress"/u);
assert.doesNotMatch(unknown, /<progress[^>]*\bvalue=/u);
const failure = render({ message: "Preview failed", error: true, detail: "Out of memory", action: { label: "Retry", run } });
assert.match(failure, /role="alert"[^>]*>[\s\S]*Preview failed[\s\S]*Out of memory/u);
assert.match(failure, /<button[^>]*>Retry<\/button>/u);
const cancelled = render({ message: "Cancelled" });
assert.match(cancelled, /role="status"[^>]*>[\s\S]*Cancelled/u);
assert.doesNotMatch(cancelled, /<(progress|button)\b/u);
console.log("Shared host activity rendered actionable, accessible progress and recovery.");
