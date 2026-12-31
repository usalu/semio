/** 🦊 Runs the exact wall browser cases against the installed Gecko test build. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname} from "node:path";
import {plugin} from "bun";

plugin({
  name:"ifc-wall-gecko",
  setup(builder) {
    builder.onLoad({filter:/ifc2x3-wall-depth-(?:absent-history-)?browser[.]test[.]ts$/u},({path}) => {
      const source=readFileSync(path,"utf8");
      const browser='import {chromium} from "playwright";';
      assert.equal(source.split(browser).length,2);
      return {
        contents:source.replace(browser,'import {firefox as chromium} from "playwright";'),
        loader:"ts",resolveDir:dirname(path),
      };
    });
  },
});
