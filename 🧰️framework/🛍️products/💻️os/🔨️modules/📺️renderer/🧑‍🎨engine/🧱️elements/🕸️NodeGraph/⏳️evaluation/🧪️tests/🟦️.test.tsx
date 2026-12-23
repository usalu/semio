// @vitest-environment jsdom
/** 🧪️ The evaluation bar against shared cases, its names computed by dom-accessibility-api and the markup checked by axe-core. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { graphEvaluation, GraphEvaluationBar, type GraphEvaluationLabels } from "../🟦️.tsx";

const labels: GraphEvaluationLabels = { computing: "Computing", of: "of", cancel: "Cancel", skipped: "not computed", run: "Evaluate again" };
const german: GraphEvaluationLabels = { computing: "Berechnet", of: "von", cancel: "Abbrechen", skipped: "nicht berechnet", run: "Erneut auswerten" };

afterEach(cleanup);

describe("node graph evaluation", () => {
  for (const row of fixture.cases) {
    it(row.name, async () => {
      const evaluation = graphEvaluation({ capabilitiesJson: JSON.stringify(row.capabilities), statusJson: JSON.stringify(row.status) });
      expect(evaluation && { phase: evaluation.phase, done: evaluation.done, total: evaluation.total }).toEqual(row.expected);
      if (!evaluation) return;
      const onAction = vi.fn();
      const { container } = render(<GraphEvaluationBar evaluation={evaluation} labels={labels} onAction={onAction} />);
      const button = container.querySelector("button");
      if (!("button" in row)) return void expect(button).toBeNull();
      expect([container.querySelector("span")!.textContent, computeAccessibleName(button!)]).toEqual([row.text, row.button]);
      fireEvent.click(button!);
      expect(onAction).toHaveBeenCalledWith(row.action);
      expect((await axe.run(container, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
      cleanup();
      const translated = render(<GraphEvaluationBar evaluation={evaluation} labels={german} onAction={onAction} />).container;
      expect([translated.querySelector("span")!.textContent, computeAccessibleName(translated.querySelector("button")!)]).toEqual([row.de!.text, row.de!.button]);
    });
  }
});
