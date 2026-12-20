import {expect,test} from "bun:test";
import { processStepTransitionV1, processReconnectTransitionV1, processTreeRowSelectorV1, readProcessSteps } from "./🟦️.ts";
import cases from "./🔣️.json";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import tree from "./🪟️tree.json";
import { processTreeEdgesV1 } from "./process-two-peer-law.ts";

test("Process step checkpoints reject stale, substituted and mismatched typed state",()=>{
 const schema={type:"array",minItems:4,items:{type:"object",required:["stage","before","a","b","pass"],properties:{stage:{type:"string"},before:{type:"array"},a:{type:"array"},b:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases)expect(processStepTransitionV1(row.stage as never,row.before,row.a,row.b)).toBe(row.pass);
});

import reconnectCases from "./🔌️reconnect.json";

test("Process reconnect requires the offline step identity and a subsequent new step",()=>{
 const schema={type:"array",minItems:8,items:{type:"object",required:["stage","before","a","b","pass"],properties:{stage:{type:"string"},before:{type:"array"},a:{type:"array"},b:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,reconnectCases)).toBe(true);
 const db=new Database(":memory:");
 const query=db.query(`WITH prior AS (SELECT value, key FROM json_each(?2)), a AS (SELECT value, key FROM json_each(?3)), b AS (SELECT value, key FROM json_each(?4)), all_steps AS (SELECT * FROM prior UNION ALL SELECT * FROM a UNION ALL SELECT * FROM b), valid AS (SELECT NOT EXISTS(SELECT 1 FROM all_steps WHERE json_extract(value,'$.index')<>key OR json_extract(value,'$.kind')<>'Cut' OR json_extract(value,'$.id') NOT GLOB 'step-*') AND (SELECT count(DISTINCT json_extract(value,'$.id')) FROM a)=(SELECT count(*) FROM a) AND (SELECT count(DISTINCT json_extract(value,'$.id')) FROM b)=(SELECT count(*) FROM b) AS ok), eq AS (SELECT ?3=?4 ab, ?2=?3 pa, ?2=?4 pb), additions AS (SELECT (SELECT count(*) FROM b)=(SELECT count(*)+1 FROM prior) AND NOT EXISTS(SELECT 1 FROM prior WHERE NOT EXISTS(SELECT 1 FROM b WHERE json_extract(b.value,'$.id')=json_extract(prior.value,'$.id'))) AS b_added, (SELECT count(*) FROM a)=(SELECT count(*)+1 FROM prior) AND NOT EXISTS(SELECT 1 FROM prior WHERE NOT EXISTS(SELECT 1 FROM a WHERE json_extract(a.value,'$.id')=json_extract(prior.value,'$.id'))) AS a_added) SELECT ok AND CASE ?1 WHEN 'initial' THEN (SELECT count(*) FROM prior)=0 AND (SELECT count(*) FROM a)=0 AND ab WHEN 'offline' THEN pa AND b_added WHEN 'caught-up' THEN pa AND ab WHEN 'after-reconnect' THEN ab AND a_added ELSE 0 END AS result FROM valid,eq,additions`);
 try{for(const row of reconnectCases){const oracle=query.get(row.stage,JSON.stringify(row.before),JSON.stringify(row.a),JSON.stringify(row.b)) as {result:number};expect(Boolean(oracle.result)).toBe(row.pass);expect(processReconnectTransitionV1(row.stage as never,row.before,row.a,row.b)).toBe(Boolean(oracle.result));}}finally{db.close();}
});

test("reads step rows and their localized inspector fields from the nested Process tree", async () => {
  for (const { locale, kinds } of tree.locales) {
    const { window } = new JSDOM(tree.html);
    const { document } = window;
    let selected = "";
    let panel = "";
    const inspector = document.querySelector('[data-tree-window-key="process3d-play-inspector.step"]')!;
    const ui = {
      async observe(selector: string, attributes: readonly string[]) {
        return [...document.querySelectorAll(selector)].map(element => ({
          text: element.textContent ?? "",
          visible: inspector.contains(element) ? panel === "inspection" : panel === "artifact",
          attributes: Object.fromEntries(attributes.map(name => [name, element.getAttribute(name)])),
        }));
      },
      async click(selector: string) {
        const panelId = /framework\.panel\.(artifact|inspection)/u.exec(selector)?.[1];
        if (panelId) {
          panel = panelId;
          if (panel === "inspection") {
            inspector.children[0]!.textContent = `ID: ${selected}`;
            inspector.children[1]!.textContent = kinds[tree.expected.findIndex(row => row.id === selected)]!;
          }
          return;
        }
        const rows = document.querySelectorAll(selector);
        expect(rows).toHaveLength(1);
        selected = rows[0]!.id.split(/[/␟]/u).at(-1)!;
      },
    };
    try {
      expect(await readProcessSteps(ui, new AbortController().signal, locale as "en" | "de")).toEqual(tree.expected);
      document.querySelector('[data-tree-window-key="stock"]')!.setAttribute("data-tree-window-length", "0");
      await expect(readProcessSteps(ui, new AbortController().signal, locale as "en" | "de")).rejects.toThrow("materialized");
    } finally {
      window.close();
    }
  }
});

test("uses canonical branch keys for visible parentage and piece selection", () => {
  const { window } = new JSDOM(tree.html);
  try {
    const rows = window.document.querySelectorAll('[data-ui-node-key="process3d-play-document"] [role="treeitem"]');
    expect(processTreeEdgesV1([...rows].map(row => ({ domId: row.id, level: Number(row.getAttribute("aria-level")) })))).toEqual(tree.edges);
    expect(window.document.querySelectorAll(processTreeRowSelectorV1("step-a"))).toHaveLength(1);
    expect(window.document.querySelectorAll(processTreeRowSelectorV1("step-a#0"))).toHaveLength(1);
    expect(window.document.querySelectorAll(processTreeRowSelectorV1("step-b"))).toHaveLength(1);
  } finally {
    window.close();
  }
});
