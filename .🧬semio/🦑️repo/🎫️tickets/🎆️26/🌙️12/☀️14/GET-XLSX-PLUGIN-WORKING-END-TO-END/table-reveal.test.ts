import * as vitest from 'vitest';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import { UiDocumentStore } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx';
import { UiNodeView } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx';
import { tableWindowStepCellV1, tablePickRectangleV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/🟦️.ts';
import { registerTests1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx';
await registerTests1(vitest as any, { UiDocumentStore, UiNodeView, tableWindowStepCellV1, tablePickRectangleV1 }, { url: pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx')).href });
