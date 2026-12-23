/** 🧬️ FormsMutation union — closed semantic mutation vocabulary for the forms document.
 * Mirrors Rust `FormMutation` (sibling `🦀️.rs`'s `KINDS`,
 * `#[serde(tag = "mutation", rename_all = "camelCase")]`), same declaration order.
 * The enum-level `rename_all` renames the VARIANTS (the `mutation` tag); every payload struct
 * carries its own `#[value(rename_all = "camelCase")]`, so every payload field is camelCase too,
 * as in the committed per-verb mutation fixtures (e.g. `"newDescription": null`).
 * Payloads are imported from each verb's own `🦠️mutation` leaf; `changeStepDescription`
 * is declared inline because that verb has no TS leaf on disk (Rust only). */

import type { ChangeFormTitle } from "./🏷️change-form-title/🦠️mutation/🟦️.ts";
import type { CreateBlock } from "./➕create-block/🦠️mutation/🟦️.ts";
import type { CreateStep } from "./🌱create-step/🦠️mutation/🟦️.ts";
import type { DeleteBlock } from "./➖delete-block/🦠️mutation/🟦️.ts";
import type { DeleteStep } from "./🗑️delete-step/🦠️mutation/🟦️.ts";
import type { MoveBlockToStep } from "./📦move-block-to-step/🦠️mutation/🟦️.ts";
import type { RenameStep } from "./✏️rename-step/🦠️mutation/🟦️.ts";
import type { ReorderStep } from "./🔀reorder-step/🦠️mutation/🟦️.ts";
import type { ReplaceBlock } from "./🔁replace-block/🦠️mutation/🟦️.ts";
import type { ChangeBlockField } from "./🎛️change-block-field/🦠️mutation/🟦️.ts";
import type { ChangeStepCondition } from "./🚦change-step-condition/🦠️mutation/🟦️.ts";
import type { ChangeFormSetting } from "./🔧change-form-setting/🦠️mutation/🟦️.ts";



/** 📝️ `change-step-description` payload — mirrors Rust `ChangeStepDescription`
 * (`📝change-step-description/🦠️mutation/🦀️.rs`); that verb has no TS leaf on disk. */
export interface ChangeStepDescription {
  id: string;
  newDescription: string | null;
  expected?: { value: string | null } | null;
}

export type FormsMutation =
  | ({ mutation: 'createStep' } & CreateStep)
  | ({ mutation: 'deleteStep' } & DeleteStep)
  | ({ mutation: 'reorderStep' } & ReorderStep)
  | ({ mutation: 'renameStep' } & RenameStep)
  | ({ mutation: 'changeStepDescription' } & ChangeStepDescription)
  | ({ mutation: 'createBlock' } & CreateBlock)
  | ({ mutation: 'deleteBlock' } & DeleteBlock)
  | ({ mutation: 'moveBlockToStep' } & MoveBlockToStep)
  | ({ mutation: 'replaceBlock' } & ReplaceBlock)
  | ({ mutation: 'changeBlockField' } & ChangeBlockField)
  | ({ mutation: 'changeFormTitle' } & ChangeFormTitle)
  | ({ mutation: 'changeStepCondition' } & ChangeStepCondition)
  | ({ mutation: 'changeFormSetting' } & ChangeFormSetting)
  | import('../📨️response/🟦️.ts').FormsResponseEvent;
