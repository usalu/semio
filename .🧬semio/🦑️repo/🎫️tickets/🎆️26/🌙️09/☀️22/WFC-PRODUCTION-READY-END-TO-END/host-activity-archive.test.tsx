import { describe, expect, it, vi } from "vitest";
import { render, fireEvent } from "@testing-library/react";
import { HostActivity } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx";
import { archiveExcessV1, encodeSavableArchiveV1, encodedArchiveExcessV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🧮️archive.ts";
import { DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import { writeDocumentArchive } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

import { BlockPalette, PALETTE_DRAG_MIME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";

describe("host activity and saved archive", () => {
 it("names progress and invokes the action; errors are alerts", () => {
  const run = vi.fn(); const view = render(<HostActivity message="Rendering" progress={{label:"Progress",value:2,max:4}} action={{label:"Cancel",run}} />);
  expect(view.getByRole("progressbar",{name:"Progress"}).getAttribute("value")).toBe("2"); fireEvent.click(view.getByRole("button",{name:"Cancel"})); expect(run).toHaveBeenCalledOnce();
  view.rerender(<HostActivity error message="Failed" detail="reason" />); expect(view.getByRole("alert").textContent).toContain("reason");
 });
 it("adds the chosen block to the selected step and exposes the drag MIME", () => {
  const add=vi.fn(); const view=render(<BlockPalette palette={[{blockKind:"cube",label:"Cube",iconId:"box"}]} targetStepId="step" onAdd={add} />);
  fireEvent.click(view.getByRole("button",{name:"Cube"})); expect(add).toHaveBeenCalledWith("step","cube"); expect(PALETTE_DRAG_MIME).toBe("application/x-semio-block-list-block-kind");
 });
 it("measures canonical bytes and refuses excess before encoding", () => {
  const doc = {parent_pack:new Uint8Array([1,2]),parent_spr:new Uint8Array([3]),members:[]}; const expected:number[]=[1]; writeDocumentArchive(expected,doc);
  const result=encodeSavableArchiveV1(doc,expected.length)!; expect([...result]).toEqual(expected); expect(archiveExcessV1(doc,expected.length)).toBeNull(); expect(archiveExcessV1(doc,expected.length-1)).toEqual({part:"document",bytes:expected.length,maximumBytes:expected.length-1}); expect(encodedArchiveExcessV1(result,expected.length-1)?.bytes).toBe(expected.length);
  const member={ordinal:0,reference:{artifact_id:"a",artifact_kind:"b",standard:"c",subset:"d"},owner:{parent:{artifact_id:"a",artifact_kind:"b",standard:"c",subset:"d"},slot:"s",child_id:"x"},envelope_pack:new Uint8Array(DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES+1)}; expect(archiveExcessV1({...doc,members:[member]})?.part).toBe("member");
 });
});
