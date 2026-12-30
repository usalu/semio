import assert from "node:assert/strict";
import type { FirefoxCommand } from "./firefox-native.ts";
import { matchesEvaluatedScalarV1 } from "../runnable-proof.ts";

export interface FirefoxFirstVisit {
  surface: string;
  locale: string;
  operator: string;
  inputName: string;
  resultLabel: string;
  outputLabel: string;
  value: number;
}

const enter = "\uE007";

/** ⌨️ Checks the public graph, inserts a primitive and verifies its edited result through native browser input. */
export async function firefoxFirstVisitV1(command: FirefoxCommand, context: string, origin: URL, expected: FirefoxFirstVisit) {
  const selector = `[data-surface-id=${JSON.stringify(expected.surface)}][data-host-snapshot-json]`;
  const evaluate = async <T>(run: (graph: HTMLElement | null, input: string) => T, input = ""): Promise<T> => {
    const expression = "JSON.stringify((" + run.toString() + ")(document.querySelector(" +
      JSON.stringify(selector) + ")," + JSON.stringify(input) + "))";
    const reply = await command<{type:string;result:{value:string}}>("script.evaluate", {target:{context},expression,awaitPromise:false});
    assert.equal(reply.type,"success",JSON.stringify(reply));
    return JSON.parse(reply.result.value);
  };
  const wait = async <T>(name: string, read: () => Promise<T | undefined | null | false>, timeout = 30_000): Promise<T> => {
    const deadline = Date.now()+timeout;
    do {
      const current = await read();
      if (current !== false && current != null) return current;
      await Bun.sleep(75);
    } while (Date.now() < deadline);
    throw new Error("Timed out waiting for " + name);
  };
  const press = async (...keys: string[]) => {
    await command("input.performActions", { context, actions: [{type:"key",id:"keyboard",actions:
      keys.flatMap(value=>[{type:"keyDown",value},{type:"keyUp",value}])}] });
  };
  const focus = (path: string) => evaluate((graph, path) => {
    const target = path ? graph?.querySelector<HTMLElement>(path) : graph;
    target?.focus();
    return !!target && document.activeElement === target;
  }, path);
  const numberOfWidgets = () => evaluate(graph => {
    const snapshot = graph?.getAttribute("data-host-snapshot-json");
    return snapshot === null || snapshot === undefined ? null : JSON.parse(snapshot).widgets.length as number;
  });

  await command("browsingContext.setViewport",{context,viewport:{width:1600,height:1000}});
  await command("browsingContext.navigate",{context,url:origin.href,wait:"interactive"},90_000);
  await wait("the visible initial graph",()=>evaluate(graph=>!!graph?.checkVisibility()),90_000);
  assert.equal(await evaluate(() => navigator.language), expected.locale);
  assert.equal(await numberOfWidgets(),0);
  assert.ok(await focus(""));
  await press("f");
  await wait("operator search",()=>focus("input:not([type=hidden]), textarea, [role=textbox]"));
  await press(...expected.operator);
  const option = await wait("operator search result",()=>evaluate((graph, operator) => {
    const item = [...(graph?.querySelectorAll<HTMLElement>("[role=option]") ?? [])].find(option =>
      (option.textContent?.trim() === operator || [...option.querySelectorAll("*")].some(child => child.textContent?.trim() === operator)) && option.checkVisibility());
    if (!item) return null;
    item.scrollIntoView({block:"nearest"});
    const bounds = item.getBoundingClientRect();
    return {x:Math.round(bounds.x+bounds.width/2),y:Math.round(bounds.y+bounds.height/2)};
  }, expected.operator));
  await command("input.performActions", {context,actions:[{type:"pointer",id:"mouse",parameters:{pointerType:"mouse"},actions:[
    {type:"pointerMove",x:option.x,y:option.y,origin:"viewport"},{type:"pointerDown",button:0},{type:"pointerUp",button:0},
  ]}]});

  const node = await wait("one added primitive",()=>evaluate(graph => {
    const snapshot = graph?.getAttribute("data-host-snapshot-json");
    const widgets = snapshot ? JSON.parse(snapshot).widgets : [];
    return widgets.length === 1 ? widgets[0].id as string : null;
  }));
  const nodeButton = `[data-graph-outline-node=${JSON.stringify(node)}] > button`;
  const focusNode = async () => {
    await wait("the node outline button",()=>focus(nodeButton));
    await press(enter);
    await wait("the focused graph node",()=>evaluate((graph,node)=>graph?.getAttribute("data-diagram-focused-node")===node,node));
    assert.ok(await focus(""));
  };
  const zoom = () => evaluate(graph => {
    const surface = [...(graph?.querySelectorAll("canvas") ?? [])].find(canvas=>"dagLayoutProbe" in canvas) as (HTMLCanvasElement & {dagLayoutProbe:{frame:string}}) | undefined;
    return surface ? JSON.parse(surface.dagLayoutProbe.frame).camera.zoom as number : null;
  });
  await focusNode();
  for (let turn=0;turn<24;turn++) {
    const previous = await wait("the graph zoom level",zoom);
    if (previous >= 1.6) break;
    await press("+");
    await wait("the increased graph zoom",async () => (await zoom() ?? previous)>previous);
  }
  await focusNode();
  const editing = await wait("the localized input editor",()=>evaluate((graph,name)=>{
    const button=[...(graph?.querySelectorAll<HTMLElement>("button") ?? [])].find(button=>{
      const label=button.getAttribute("aria-label") ?? button.textContent?.trim();
      return button.checkVisibility() && (label===name || label?.startsWith(name+": "));
    });
    button?.focus();
    return !!button && document.activeElement===button;
  },expected.inputName));
  assert.ok(editing);
  await press(enter);
  await wait("the localized input control",()=>focus(`[aria-label=${JSON.stringify(expected.inputName)}]:is(input,textarea,[role=textbox],[role=spinbutton])`));
  const modifier = process.platform === "darwin" ? "\uE03D" : "\uE009";
  await command("input.performActions", { context, actions: [{type:"key",id:"keyboard",actions:[
    {type:"keyDown",value:modifier},{type:"keyDown",value:"a"},{type:"keyUp",value:"a"},{type:"keyUp",value:modifier},
  ]}] });
  await press(...String(expected.value),enter);
  await wait("the evaluated result",async ()=>{
    const text=await evaluate((graph,path)=>graph?.querySelector(path)?.textContent ?? "",nodeButton);
    return matchesEvaluatedScalarV1(text,expected.resultLabel,expected.outputLabel,expected.value);
  });
  return {node,operator:expected.operator,value:expected.value};
}
