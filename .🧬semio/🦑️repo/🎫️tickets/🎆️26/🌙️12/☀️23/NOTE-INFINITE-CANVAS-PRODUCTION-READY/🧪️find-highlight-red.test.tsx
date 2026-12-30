import { render, fireEvent, screen, waitFor } from "@testing-library/react";
import { useEffect } from "react";
import { it, expect, vi } from "vitest";
import { UIFindProvider, UIFind, useUIFind } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔎️ShellSearch/🟦️.tsx";

it("activates the highlighted Find item on the first Enter", async () => {
 const selected=vi.fn();
 function Seed(){const find=useUIFind();useEffect(()=>{find.setFindItems([{id:"first",label:"Alpha one"},{id:"second",label:"Alpha two"}]);find.setOnFindItem(selected);return ()=>find.setOnFindItem(undefined);},[find.setFindItems,find.setOnFindItem]);return null;}
 render(<UIFindProvider><Seed/><UIFind open onOpenChange={()=>{}}/></UIFindProvider>);
 const input=screen.getByRole("combobox");
 fireEvent.change(input,{target:{value:"Alpha"}});
 await waitFor(()=>expect(screen.getAllByRole("option")).toHaveLength(2));
 fireEvent.keyDown(input,{key:"ArrowDown"});
 const active=()=>document.getElementById(input.getAttribute("aria-activedescendant")??"")?.getAttribute("data-command-item-id");
 await waitFor(()=>expect(active()).toBe("second"));
 fireEvent.keyDown(input,{key:"Enter"});
 expect(selected).toHaveBeenLastCalledWith("second");
});
