import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, expect, it } from "vitest";
import { JSDOM } from "jsdom";
import { ShellFaultNotice } from "../🟦️.tsx";
import fixture from "./🔣️.json";

afterEach(cleanup);

it.each(fixture.cases)("renders the shared fault notice $id", ({boundary,label,message,retry}) => {
 let attempts=0;
 const view=render(createElement(ShellFaultNotice,{boundaryId:boundary,fallbackLabel:label as never,message,...retry?{onRetry:()=>{attempts++;}}:{}}));
 const alert=view.getByRole("alert");
 expect(alert.getAttribute("data-shell-fault-boundary")).toBe(boundary);
 expect(alert.textContent).toContain(label);expect(alert.textContent).toContain(message);
 const parsed=new JSDOM(view.container.innerHTML).window.document;
 expect(parsed.querySelector('[role="alert"]')?.textContent).toContain(message);
 const button=view.queryByRole("button");
 expect(button!==null).toBe(retry);
 if(button)fireEvent.click(button);
 expect(attempts).toBe(retry?1:0);
});
