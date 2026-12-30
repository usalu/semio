const fs = require("fs"), ts = require("typescript"), vm = require("vm"), React = require("react"), { renderToStaticMarkup } = require("react-dom/server"), { JSDOM } = require("jsdom"), assert = require("assert");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch";
const source = fs.readFileSync(root + "/🟦️.tsx", "utf8");
const code = ts.transpileModule(source, { compilerOptions: { jsx: ts.JsxEmit.ReactJSX, module: ts.ModuleKind.CommonJS } }).outputText;
const context = { exports: {}, require }; vm.runInNewContext(code, context);
const cases = JSON.parse(fs.readFileSync(root + "/🧪️tests/🔣️.json", "utf8"));
for (const row of cases) {
  const calls = []; const props = { locale: row.locale, locked: false, onChange: x => calls.push(x) };
  const element = context.exports.ShellLanguageSwitchV1(props);
  const document = new JSDOM(renderToStaticMarkup(React.createElement(context.exports.ShellLanguageSwitchV1, props))).window.document;
  const select = document.querySelector("select"); assert.equal(select.getAttribute("aria-label"), row.label); assert.equal(select.value, row.locale);
  element.props.onChange({ currentTarget: { value: row.next } }); assert.deepEqual(calls, [row.next]);
  element.props.onChange({ currentTarget: { value: "unknown" } }); assert.deepEqual(calls, [row.next]);
  assert(new JSDOM(renderToStaticMarkup(React.createElement(context.exports.ShellLanguageSwitchV1, {...props, locked:true}))).window.document.querySelector("select").disabled);
}
console.log("language switch: both locale cases, invalid input and lock pass");
