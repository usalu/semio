// @vitest-environment jsdom
import * as vitest from "vitest";
import { registerTests1 } from "../🧪️text-keyboard-law/🟦️.tsx";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
await registerTests1(vitest as never, { UiDocumentStore, UiNodeView }, { url: import.meta.url });
