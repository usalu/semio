/** ♿️ A stepper or slider inside a field carries its description, required and invalid state (oracle: dom-accessibility-api). */
import { computeAccessibleDescription, computeAccessibleName } from "dom-accessibility-api";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { Field } from "../../🟦️.tsx";
import { fieldAssociation } from "../../🔗️association/🟦️.ts";
import { Stepper } from "../../../🪜️Stepper/🟦️.tsx";
import { Slider } from "../../../🎚️Slider/🟦️.tsx";
import { NumberStepperView, SelectView, SliderView, ToggleView } from "../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx";
import { fieldControlAssociation } from "../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/label-target.ts";

const { id, description, error } = fixture.field;
const controls = {
  stepper: { selector: "input", draw: (state: object) => <Stepper id={`${id}.control`} value={3} {...state} /> },
  slider: { selector: '[role="slider"]', draw: (state: object) => <Slider id={`${id}.control`} value={[3]} min={0} max={9} {...state} /> },
};

describe.each(Object.entries(controls))("%s in a field", (kind, control) => {
  it.each(fixture.cases)("$id", ({ required, invalid }) => {
    const association = fieldAssociation(id, `${id}.control`, true, invalid);
    const view = render(
      <Field id={id} controlId={`${id}.control`} label="Age" description={description} required={required} error={invalid ? error : undefined}>
        {control.draw({ "aria-describedby": association.describedBy, "aria-required": required, "aria-invalid": invalid, "aria-errormessage": association.error })}
      </Field>,
    );
    const target = view.container.querySelector(control.selector)!;
    expect(computeAccessibleDescription(target)).toContain(description);
    expect(computeAccessibleDescription(target).includes(error)).toBe(invalid);
    expect(target.getAttribute("aria-invalid")).toBe(invalid ? "true" : null);
    expect(target.getAttribute("aria-errormessage")).toBe(invalid ? `${id}.error` : null);
    if (kind === "stepper") expect(target.getAttribute("aria-required")).toBe(required ? "true" : null);
    else expect(computeAccessibleDescription(target).includes("Required")).toBe(required);
    expect(view.queryAllByRole("alert")).toHaveLength(invalid ? 1 : 0);
    view.unmount();
  });
});

const views = { stepper: { View: NumberStepperView, type: "numberStepper" }, slider: { View: SliderView, type: "slider" } };

it.each(Object.entries(views))("the interpreter's %s reads its field", (kind, { View, type }) => {
  const record = { id: 2, key: "age", accessibility: {}, component: { type, value: 3, min: 0, max: 9, step: 1, uniform: true } };
  const field = { label: `${id}.label`, describedBy: `${id}.description`, required: true, invalid: false };
  const context = { controls: { surface: () => "test", disabled: () => false, value: () => undefined }, field };
  const view = render(<><p id={`${id}.description`}>{description}</p><View record={record as never} context={context as never} /></>);
  const target = view.container.querySelector(controls[kind as keyof typeof controls].selector)!;
  expect(computeAccessibleDescription(target)).toContain(description);
  if (kind === "stepper") expect(target.getAttribute("aria-required")).toBe("true");
  else expect(computeAccessibleDescription(target)).toContain("Required");
});

it.each(["checkbox", "switch"].flatMap((appearance) => fixture.cases.map((row) => ({ appearance, ...row }))))("the interpreter's $appearance reads its field, $id", ({ appearance, required, invalid }) => {
  const record = { id: 3, key: "consent", accessibility: {}, component: { type: "toggle", on: false, appearance, icon: "check" } };
  const field = { label: `${id}.label`, describedBy: invalid ? `${id}.description ${id}.error` : `${id}.description`, error: invalid ? `${id}.error` : undefined, required, invalid };
  const context = { controls: { surface: () => "test", disabled: () => false, value: () => undefined }, field };
  const view = render(<><p id={`${id}.label`}>Consent</p><p id={`${id}.description`}>{description}</p><p id={`${id}.error`}>{error}</p><ToggleView record={record as never} context={context as never} /></>);
  const target = view.container.querySelector(appearance === "checkbox" ? "input" : "button")!;
  expect(computeAccessibleDescription(target)).toContain(description);
  expect(computeAccessibleDescription(target).includes(error)).toBe(invalid);
  expect(target.getAttribute("aria-invalid")).toBe(invalid ? "true" : null);
  expect(target.getAttribute("aria-errormessage")).toBe(invalid ? `${id}.error` : null);
  if (appearance === "checkbox") expect(target.getAttribute("aria-required")).toBe(required ? "true" : null);
  else expect(computeAccessibleDescription(target).includes("Required")).toBe(required);
  view.unmount();
});

it("the interpreter's checkbox shows its text and toggles from it", () => {
  const record = { id: 4, key: "tags.a", accessibility: {}, component: { type: "toggle", on: false, appearance: "checkbox", icon: "check", text: "Structural" } };
  const context = { controls: { surface: () => "test", disabled: () => false, value: () => undefined }, field: undefined };
  const view = render(<ToggleView record={record as never} context={context as never} />);
  const box = view.container.querySelector("input")!;
  expect(view.getByText("Structural").closest("label")).toBe(box.closest("label"));
  expect(computeAccessibleName(box)).toBe("Structural");
  view.unmount();
});

it.each(fixture.segmented)("the field label names $id and every radio keeps its option", ({ question, options }) => {
  const record = { id: 5, key: "pet", accessibility: {}, component: { type: "select", appearance: "segmented", value: "", items: options.map((label) => ({ value: label, label })) } };
  const context = { controls: { surface: () => "test", disabled: () => false, value: () => undefined } };
  const relation = fieldControlAssociation(context as never, { type: "container", role: "field" } as never, id, record as never);
  const view = render(<Field id={id} controlId={relation.target} label={question}><SelectView record={record as never} context={relation.context} /></Field>);
  expect(computeAccessibleName(view.getByRole("radiogroup"))).toBe(question);
  expect(view.getAllByRole("radio").map((radio) => computeAccessibleName(radio))).toEqual(options);
  view.unmount();
});
