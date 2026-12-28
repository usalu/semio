/** 🕳️ An empty drawing says how to begin, until the first input. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { CanvasEmptyHintV1 } from "../../🕳️empty-hint/🟦️.tsx";

const drawing = (total: number) => JSON.stringify([{ role: "meta", outline: { total, rows: [] } }]);
const words = "Pick a tool and draw, or drop a file here";

function Host({ layersJson }: { readonly layersJson: string | undefined }) {
  const surface = React.useRef<HTMLDivElement>(null);
  return (
    <div ref={surface} data-testid="surface">
      <CanvasEmptyHintV1 layersJson={layersJson} surface={surface} />
    </div>
  );
}

describe("empty drawing hint", () => {
  afterEach(cleanup);

  it("shows on an empty drawing only, never where the guest says nothing about its layers", () => {
    for (const [layersJson, shown] of [[drawing(0), true], [drawing(2), false], ["[]", false], [undefined, false]] as const) {
      const view = render(<Host layersJson={layersJson} />);
      expect(view.queryByText(words) !== null, String(layersJson)).toBe(shown);
      cleanup();
    }
  });

  it("leaves with the first input, not with a Tab that only moves focus, and returns for the next empty drawing", () => {
    for (const input of [(e: Element) => fireEvent.pointerDown(e), (e: Element) => fireEvent.keyDown(e, { key: "r" }), (e: Element) => fireEvent.drop(e)]) {
      const view = render(<Host layersJson={drawing(0)} />);
      fireEvent.keyDown(view.getByTestId("surface"), { key: "Tab" });
      expect(view.queryByText(words)).not.toBeNull();
      input(view.getByTestId("surface"));
      expect(view.queryByText(words)).toBeNull();
      view.rerender(<Host layersJson={drawing(1)} />);
      view.rerender(<Host layersJson={drawing(0)} />);
      expect(view.queryByText(words)).not.toBeNull();
      cleanup();
    }
  });
});
