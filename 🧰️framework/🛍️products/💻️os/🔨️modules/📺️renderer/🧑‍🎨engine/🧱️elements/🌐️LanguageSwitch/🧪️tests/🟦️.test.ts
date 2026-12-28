import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import cases from "./cases.json" with {type:"json"};
import { ShellLanguageSwitchV1 } from "../🟦️.tsx";

test.each(cases)("$locale language switch, locked=$locked", row=>{
 const rendered=renderToStaticMarkup(createElement(ShellLanguageSwitchV1,{locale:row.locale as "en"|"de",locked:row.locked,onChange:()=>{}}));
 const dom=new JSDOM(rendered);
 try{
  const input=dom.window.document.querySelector("select")!;
  expect(input.getAttribute("aria-label")).toBe(row.label);
  expect(input.disabled).toBe(row.locked);
  expect(input.value).toBe(row.locale);
  expect([...input.options].map(option=>[option.value,option.lang,option.textContent])).toEqual([["en","en","English"],["de","de","Deutsch"]]);
 }finally{dom.window.close();}
});
