import * as React from "react";
import { render, fireEvent, act } from "@testing-library/react";
import { it, expect } from "vitest";
import { Popover, PopoverContent, PopoverTrigger } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗨️Popover/🟦️.tsx";
it("preserves the next control after focus exits the popover", () => {
 const view=render(<><Popover><PopoverTrigger>Paint</PopoverTrigger><PopoverContent><button>Colour</button></PopoverContent></Popover><button>Next control</button></>);
 fireEvent.click(view.getByRole("button", {name:"Paint"}));
 expect(document.activeElement).toBe(view.getByRole("button", {name:"Colour"}));
 const next=view.getByRole("button", {name:"Next control"});
 act(()=>next.focus());
 expect(document.querySelector("[data-slot=popover-content]")).toBeNull();
 expect(document.activeElement).toBe(next);
});

import { ColourPicker } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🟦️.tsx";
it("escape does not commit an unfinished colour value",()=>{const picks:string[]=[];const v=render(<ColourPicker id="paint2" label="Paint2" value="#ff0000" onPick={x=>picks.push(x)}/>);fireEvent.click(v.getByRole("button",{name:/Paint2/}));const input=document.querySelector("input.font-mono") as HTMLInputElement;fireEvent.change(input,{target:{value:"#00ff00"}});input.focus();fireEvent.keyDown(input,{key:"Escape"});expect(picks).toEqual([]);});

it("escape discards unfinished colour text across reopening",()=>{const v=render(<ColourPicker id="paint3" label="Paint3" value="#ff0000" onPick={()=>{}}/>);const trigger=v.getByRole("button",{name:/Paint3/});fireEvent.click(trigger);const input=document.querySelector("input.font-mono") as HTMLInputElement;const initial=input.value;input.focus();fireEvent.change(input,{target:{value:"#00ff00"}});fireEvent.keyDown(input,{key:"Escape"});fireEvent.click(trigger);expect((document.querySelector("input.font-mono") as HTMLInputElement).value).toBe(initial);});
