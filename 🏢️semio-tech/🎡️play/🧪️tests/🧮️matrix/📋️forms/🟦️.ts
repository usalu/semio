/** 📋️ The Forms pane of the Play matrix: how it mounts (pane `forms`, the shared first-use tour control) and the label catalogues its matrix names come from (the Forms terminology table and the shell chrome), so no row spells a label.
 * @see ./🔣️.json
 * @see ../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs */
import {productLabelCataloguesV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import {fileURLToPath} from "node:url";
import type {PlayPaneMountV1} from "../🟦️.ts";

/** 🏔️ Forms mounts as pane `forms`; its tour closes through the shell's `ui.introduction.skip` button. */
export const FORMS_MATRIX_MOUNT_V1:PlayPaneMountV1=Object.freeze({pane:"forms",settleMs:2000,introduction:{role:"button",id:"ui.introduction.skip"}});

/** 🏷️ The catalogues the Forms matrix references: `forms:` the Forms terminology, `ui:` the shell chrome. */
export const FORMS_MATRIX_LABELS_V1=productLabelCataloguesV1(fileURLToPath(new URL("../../../../../",import.meta.url)),{ui:{kind:"ui-chrome"},forms:{kind:"rust-terminology",file:"✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs"}});
