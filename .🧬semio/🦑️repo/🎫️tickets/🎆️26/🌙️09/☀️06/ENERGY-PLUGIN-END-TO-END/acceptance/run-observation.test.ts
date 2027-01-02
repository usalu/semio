import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import * as files from "./files.ts";
import fixture from "./run-observation-law.json" with {type: "json"};
import schema from "./run-observation-schema.json" with {type: "json"};

test("acceptance pairs the visible run ID and state in the same live read", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const recorded = db.query(`SELECT count(*) AS matches FROM json_each(?1)
    WHERE value ->> 'id' = ?2 AND value ->> 'state' = ?3`);
  for (const row of fixture) {
    const dom = new JSDOM('<div id="view/energy-run"></div><div id="view/energy-simulation-live-region"></div>', {runScripts: "outside-only"});
    try {
      const set = ({id, state}: typeof row.previous) => {
        dom.window.document.getElementById("view/energy-run")!.textContent = id;
        dom.window.document.getElementById("view/energy-simulation-live-region")!.textContent = state;
      };
      set(row.previous);
      const changeAfterRead = {
        locator(selector: string) {
          return {first: () => ({
            async evaluate(read: (identity: HTMLElement) => unknown, _: unknown, options: {timeout: number}) {
              expect(options.timeout).toBe(500);
              const identity = dom.window.document.querySelector(selector);
              const seen = dom.window.eval(`(${read.toString()})`)(identity);
              set(row.following);
              return seen;
            },
          })};
        },
      };
      expect(recorded.get(JSON.stringify([row.previous, row.following]), row.previous.id, row.following.state)).toEqual({matches: 0});
      expect(await files.observeSimulationRun({page: changeAfterRead}), row.name).toEqual(row.previous);
      expect(await files.observeSimulationRun({page: changeAfterRead}), row.name).toEqual(row.following);
    } finally {dom.window.close();}
  }
  const closed = {locator: () => ({first: () => ({evaluate: async () => { throw new Error("closed"); }})})};
  expect(await files.observeSimulationRun({page: closed})).toEqual({id: "", state: ""});
});
