import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { BoardAnnotations } from "./🟦️.tsx";
import fixture from "./🔣️.json";

test("renders bounded screen-space board annotations as text", () => {
  const html = renderToStaticMarkup(<BoardAnnotations frame={JSON.stringify(fixture)} />);
  expect(html).toContain("Flow &amp; &lt;value&gt;");
  expect(html).toContain("Port");
  expect(html).toContain("left:14px");
  expect(html).toContain("top:25px");
  expect(renderToStaticMarkup(<BoardAnnotations frame="invalid" />)).toBe("");
});
