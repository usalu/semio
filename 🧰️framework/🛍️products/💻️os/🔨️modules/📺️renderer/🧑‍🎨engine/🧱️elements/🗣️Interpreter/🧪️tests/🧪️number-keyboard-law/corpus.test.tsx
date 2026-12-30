import * as vitest from "vitest";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
import { registerTests1 } from "./🟦️.tsx";
await registerTests1(vitest as never, { UiDocumentStore, UiNodeView }, { url: import.meta.url });
