/** 🔍 Offline check of the Forms matrix: schema admission and both-language label resolution, no browser. */
import matrix from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🧮️matrix/📋️forms/🔣️.json" with {type:"json"};
import {FORMS_MATRIX_LABELS_V1} from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🧮️matrix/📋️forms/🟦️.ts";
import {admitMatrixLabelsV1,parseMatrixV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import {resolveLabelPairV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
for(const reference of ["forms:next","forms:submit","forms:submitted","forms:respond_again"])console.log("[DEBUG]",reference,JSON.stringify(resolveLabelPairV1(FORMS_MATRIX_LABELS_V1,reference)));
const parsed=parseMatrixV1(matrix);admitMatrixLabelsV1(parsed,FORMS_MATRIX_LABELS_V1);console.log("[DEBUG] admitted",parsed.rows.length,"rows");
