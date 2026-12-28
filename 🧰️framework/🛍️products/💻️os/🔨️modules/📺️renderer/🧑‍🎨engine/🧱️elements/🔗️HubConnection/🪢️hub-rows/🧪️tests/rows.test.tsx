import { afterEach, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { HubRowItem, HubRowList } from "../🟦️.tsx";
import cases from "./scroll.json";

afterEach(cleanup);

it.each(Object.values(cases.labels))("keeps the %s roster as a single named list of contiguous rows", label => {
  const view = render(<HubRowList aria-label={label}>{Array.from({ length: cases.long }, (_, i) =>
    <HubRowItem key={i}><button data-shared-border-cell="">{i}</button></HubRowItem>
  )}</HubRowList>);
  const list = view.getByRole("list", { name: label });
  expect(list.dataset.sharedBorderScroll).toBe("vertical");
  const items = view.getAllByRole("listitem");
  expect(items).toHaveLength(cases.long);
  expect(items.every(item => item.parentElement === list)).toBe(true);
  expect(view.getAllByRole("button")).toHaveLength(cases.long);
});
