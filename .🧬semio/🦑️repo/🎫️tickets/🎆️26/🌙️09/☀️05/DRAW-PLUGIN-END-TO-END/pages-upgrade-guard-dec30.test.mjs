import assert from "node:assert/strict";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { holdDrawUpdate } from "./pages-upgrade-guard-dec29.mjs";

const browserPage = () => {
  const window = new EventTarget();
  const worker = Object.assign(new EventTarget(), { controller: {}, startMessages() {} });
  const globals = { window, navigator: { serviceWorker: Object.assign(worker, {
    getRegistration: async () => ({ scope: "https://draw.test/" }),
  }) } };
  const evaluate = (fn, input) => runInNewContext(`(${fn.toString()})(input)`, {...globals, input});
  const page = {
    evaluate,
    waitForFunction: async (fn, input) => assert.equal(await evaluate(fn, input), true),
    goto: async () => ({ status: () => 200 }),
    title: async () => "Draw update test gate",
    bringToFront: async () => {},
    close: async () => {},
  };
  return { page, window, worker };
};

test("the browser upgrade gate declines the first preparation and acknowledges a fresh retry", async () => {
  const main = browserPage(), other = browserPage();
  main.page.context = () => ({ newPage: async () => other.page });
  const gate = await holdDrawUpdate(main.page, {});
  const replies = [];
  const prepare = attempt => {
    main.window.dispatchEvent(new Event("semio:before-update"));
    other.worker.dispatchEvent(Object.assign(new Event("message"), {
      data: {type:"semio.prepare"},
      ports: [{postMessage: approved => replies.push({attempt, approved})}],
    }));
  };

  prepare(1);
  await gate.waitForPreparation(1);
  await gate.reply(false);
  assert.deepEqual(replies, [{attempt:1, approved:false}]);

  prepare(2);
  await gate.waitForPreparation(2);
  await gate.reply(true);
  assert.deepEqual(replies, [{attempt:1, approved:false},{attempt:2, approved:true}]);
  main.window.dispatchEvent(new Event("semio:before-update"));
  await gate.waitForReloadPreparation(3);
  await gate.close();
});
