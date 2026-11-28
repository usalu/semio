/** 🏔️ Forms matrix file: mounts the Forms pane in English and German, fail-fast per phase (one bun test per language; one file per row so a suite spreads rows over machines).
 * @see ../../🔣️.json */
import matrix from "../../🔣️.json" with {type:"json"};
import {playMatrixTestsV1} from "../../../🟦️.ts";
import {FORMS_MATRIX_LABELS_V1 as labels,FORMS_MATRIX_MOUNT_V1 as mount} from "../../🟦️.ts";

playMatrixTestsV1(matrix,mount,labels,"mount");
