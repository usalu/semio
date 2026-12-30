/** 🪪️ What the navbar's picker calls the document on screen. One rule over the one name the shell shows, whoever changed it: the chosen example's name while the document
 * is still named as it was when that example was chosen, the document's own name as soon as it is called anything else. A document of the browser library says itself which example it was born from
 * (`origin`, `null` for none), so there nothing else is remembered. */
import * as React from "react";
import { NavbarExampleSelect, useShellScope } from "@semio-tech/ui-react";
import { NEW_DOCUMENT_COMMAND_V1 } from "../🆕️new-document/🟦️.ts";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";

export const ShownDocumentContextV1 = React.createContext<Readonly<{ name: string | null; program: string; locale: string; origin?: string | null }>>({ name: null, program: "", locale: "" });

/** 🏷️ The name somebody gave the document; empty for none and for the name every new document starts with, in any language. */
export function givenDocumentNameV1(name: string | null): string {
  const untitled = Object.values(NEW_DOCUMENT_COMMAND_V1.untitled);
  return name === null || untitled.includes(name.replace(/ \d+$/u, "")) ? "" : name;
}

/** 🧪️ The example picker, naming the document of {@link ShownDocumentContextV1}. */
export function ShownDocumentPickerV1({ onValueChange, ...props }: Omit<React.ComponentProps<typeof NavbarExampleSelect>, "documentName">): React.ReactElement {
  const { name, program, locale, origin } = React.useContext(ShownDocumentContextV1);
  const { storage } = useShellScope();
  const key = `semio.shell.example-chosen-over.${program}`;
  const given = givenDocumentNameV1(name);
  const example = props.options.some((option) => option.id === props.value);
  const documentName = name === null ? null : given !== "" && given !== (storage.get(key) ?? "") ? given : example ? null : given || name || localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, locale);
  const choose = (exampleId: string): void => { storage.set(key, given); onValueChange(exampleId); };
  if (origin === undefined) return <NavbarExampleSelect {...props} documentName={documentName} onValueChange={choose} />;
  const born = props.options.find((option) => option.id === origin);
  const untouchedName = born !== undefined && (givenDocumentNameV1(name) === "" || name === born.label);
  return <NavbarExampleSelect {...props} value={born?.id ?? ""} documentName={untouchedName ? null : name || localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, locale)} onValueChange={onValueChange} />;
}
