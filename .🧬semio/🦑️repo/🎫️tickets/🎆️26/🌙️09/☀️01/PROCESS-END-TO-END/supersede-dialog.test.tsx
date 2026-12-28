import React from "react";
import { render, waitFor } from "@semio-tech/ui-react/test";
import { expect, it } from "vitest";
import { SupersedeGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { SupersedeDialogV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.tsx";
it("unmount retires a visible replacement question", async () => { const gate = new SupersedeGateV1(); gate.connect({ capture: () => ({ name: "Document", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) }); const view = render(<SupersedeDialogV1 gate={gate} locale="en" />); const result = gate.allow(); await waitFor(() => expect(view.getByRole("alertdialog")).toBeTruthy()); view.unmount(); expect(await result).toBe(false); });
