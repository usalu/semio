/** 📢️ Law: a surface's wait is announced as words, whatever label form carries them. */
import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { TreeStatusAnnouncement } from "../🟦️.tsx";

afterEach(cleanup);

describe("📢️ the tree status announcement", () => {
  it("speaks a tiered label as its words", () => {
    const view = render(<TreeStatusAnnouncement text={{ normal: "No data", expert: "Empty" }} busy={false} />);
    expect(view.getByRole("status").textContent).toMatch(/^(No data|Empty)$/u);
  });
});
