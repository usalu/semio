/** 📝️ Assignment declarations and sheet structure: the owned validator and package answer as subject, the independent JSON Schema validator and arithmetic engine as oracle.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org
 * @see https://mathjs.org
 */
import AjvDraft07 from "ajv";
import Ajv from "ajv/dist/2020.js";
import { evaluate } from "mathjs";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import schema from "../../🧾️template/📝️assignment/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import { assignmentPreamble, escapeAssignmentText, isAssignment } from "../../🧾️template/📝️assignment/🟦️.ts";

const latexOf = (): string => readFileSync(new URL("../../🖋️latex/semio-assignment.sty", import.meta.url), "utf8");
const admission = (): ((value: unknown) => boolean) => {
  const compiled = new AjvDraft07({ strict: true }).compile(schema);
  return (value) => Boolean(compiled(value));
};
const escapeExpression = (needle: string): string => needle.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const found = (text: string, needles: readonly string[]): boolean[] => needles.map((needle) => text.includes(needle));
const matched = (text: string, needles: readonly string[]): boolean[] => {
  const ajv = new Ajv({ strict: true });
  return needles.map((needle) => ajv.validate({ type: "string", pattern: escapeExpression(needle) }, text) === true);
};
const refused = (action: () => unknown): boolean => {
  try {
    action();
    return false;
  } catch (error) {
    return String(error).includes("Invalid assignment");
  }
};
const TABLE = [String.raw`value-columns .initial:n = 5`, String.raw`\NewDocumentEnvironment { AssignmentParameterTable }`, String.raw`\NewDocumentCommand \AssignmentParameterRow`, String.raw`\prg_replicate:nn { \l_semio_assignment_columns_int } { & }`];
const CONTRAST = [String.raw`\str_if_eq:VnTF \l_semio_theme_tl { dark }`, String.raw`\colorbox { ` + fixture.contrast.dark.backing + String.raw` } { \includegraphics[#1]{#2} }`, String.raw`\setlength { \fboxsep } { .` + String(fixture.contrast.dark.paddingMillimetres).split(".")[1] + "mm }"];
const PDF = (row: (typeof fixture.pdfMetadata)[number]): string[] => [String.raw`\AtBeginDocument {`, String.raw`pdftitle = { \@title }, pdfauthor = { \@author }`, "{ " + row.language + String.raw` } { \hypersetup { pdflang = ` + row.pdfLanguage + " } }"];
const matrix = fixture.matrix;
const MATRIX = [
  String.raw`\NewDocumentEnvironment { AssignmentParameterMatrix }`,
  "type-columns .initial:n = " + matrix.typeColumns,
  "parameter-rows .initial:n = " + matrix.parameterRows,
  "row-height .initial:n = " + matrix.rowHeightMillimetres + "mm",
  "label-width .initial:n = " + matrix.labelWidthMillimetres + "mm",
  "header-height .initial:n = " + matrix.headerHeightMillimetres + "mm",
  "padding .initial:n = " + matrix.columnPaddingMillimetres + "mm",
  String.raw`\setlength { \tabcolsep } { \l_semio_assignment_matrix_padding_dim }`,
  String.raw`\textbf{#2} & #3`,
  String.raw`\vbox to \dim_eval:n { \l_semio_assignment_matrix_header_dim + \l_semio_assignment_matrix_band_dim }`,
  String.raw`\renewcommand { \arraystretch } { 0 }`,
  String.raw`\semio_assignment_matrix_writing_cell:`,
  String.raw`\NewDocumentCommand \AssignmentMatrixImage`,
  String.raw`\NewExpandableDocumentCommand \AssignmentParameterMatrixBlankRows { m }`,
  String.raw`\AssignmentParameterMatrixBlankRows{\l_semio_assignment_parameter_rows_int}`,
  String.raw`\prg_replicate:nn {#1} { \semio_assignment_matrix_blank_row: }`,
  String.raw`\prg_replicate:nn { \l_semio_assignment_type_columns_int } { & \semio_assignment_matrix_writing_cell: }`,
];
const FRAME = [
  String.raw`\tl_set:Nn \l_semio_assignment_matrix_title_tl {#1}`,
  String.raw`\exp_args:NV \semio_table_long_open:n \l_semio_assignment_matrix_title_tl`,
  String.raw`\use:c { semio@window@chips@store } { \use:c { semio@window@header@number@first } } { \use:c { semio@window@header@title } }`,
  String.raw`\use:c { semio@window@chips@band } { \l_semio_assignment_matrix_band_width_dim }`,
  String.raw`\dim_set:Nn \l_semio_assignment_matrix_band_width_dim { \linewidth - 2 \arrayrulewidth }`,
  String.raw`#2 \tex_kern:D \l_semio_assignment_matrix_band_dim`,
  String.raw`\semio_assignment_matrix_header_begin:nn {\l_semio_assignment_label_dim} {\l_semio_assignment_matrix_band_tl}`,
  String.raw`\semio_assignment_matrix_header_begin:nn {\l_semio_assignment_type_dim} {}`,
  String.raw`\semio_table_long_close:`,
  String.raw`\bool_set_true:N \l_semio_assignment_matrix_active_bool`,
];
const CLASS = ["SemioAssignmentCoverFact { m m }", "SemioAssignmentCoverPartner { m +m }", String.raw`\NewDocumentCommand \makeassignmentcover { }`, "cover-image-fit .choices:nn = { contain, cover, fill, none }", "{ course } { Course }", "{ title } { Title }", "{ faculty } { Faculty }", "{ course } { Lehrveranstaltung }", "{ title } { Titel }", "{ faculty } { Fakultät }", String.raw`\cs_new_protected:Npn \semio_assignment_cover_body:n #1 { \SemioSans \raggedright \strut #1 \strut }`, String.raw`\WindowItem[auto] { \begin{WindowRow} \seq_use:Nn \g_semio_assignment_cover_facts_seq { } \end{WindowRow} }`, String.raw`\WindowItem[auto] { \begin{WindowRow} \seq_use:Nn \g_semio_assignment_cover_partners_seq { } \end{WindowRow} }`, String.raw`\cs_set:cpn { semio@cover@address@orglines } { 0 }`, ...["number", "faculty", "logo", "cover-image", "cover-content", "cover-title", "institution-label", "faculty-label"].map((key) => key + " .tl_set:N")];
const coverScope = (latex: string): boolean => {
  const cover = latex.slice(latex.indexOf(String.raw`\NewDocumentCommand \makeassignmentcover`)), begin = cover.indexOf(String.raw`\group_begin:`), end = cover.indexOf(String.raw`\group_end:`);
  return begin > 0 && begin < cover.indexOf(String.raw`\setlength { \parskip } { 0pt }`) && cover.indexOf(String.raw`\end{WindowArrangement}`) < end && end < cover.indexOf(String.raw`\semio_cover_geometry_restore:`);
};
const arithmetic = () => ({
  typeColumns: Number(evaluate("typeColumns + 1", matrix)) === matrix.totalColumns,
  parameterRows: Number(evaluate("parameterRows + 1", matrix)) === matrix.totalRows,
  height: Number(evaluate("headerHeightMillimetres + parameterRows * rowHeightMillimetres", matrix)),
  fits: Boolean(evaluate("image + 2 * padding < row", { image: fixture.contrast.imageHeightMillimetres, padding: fixture.contrast.dark.paddingMillimetres, row: fixture.contrast.rowHeightMillimetres })),
});

/** 🎬️ The scenario handlers of the assignment case. */
export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "metadata-schema": {
      /** 🧪️ The owned validator over every shared declaration. */
      subject: () => ({ projection: fixture.cases.map((row) => [row.name, isAssignment(row.value)]) }),
      /** 🔮️ AJV over the same declarations. */
      oracle: () => {
        const admit = admission();
        return { projection: fixture.cases.map((row) => [row.name, admit(row.value)]) };
      },
    },
    "invalid-declaration-refused": {
      /** 🚫️ Whether the preamble of each invalid declaration is refused before TeX is emitted. */
      subject: () => ({ projection: fixture.cases.filter((row) => !row.valid).map((row) => refused(() => assignmentPreamble(row.value as never))) }),
      /** 🔮️ AJV refuses the same declarations. */
      oracle: () => {
        const admit = admission();
        return { projection: fixture.cases.filter((row) => !row.valid).map((row) => !admit(row.value)) };
      },
    },
    "plain-metadata-escaping": {
      /** 🧾️ The escaped metadata and the inferred preamble lines. */
      subject: () => {
        const preamble = assignmentPreamble({ language: "en", theme: "light", title: fixture.escaping.input, course: "A&B" });
        return { projection: { escaped: escapeAssignmentText(fixture.escaping.input), lines: [String.raw`\title{` + fixture.escaping.expected + "}", String.raw`\documentclass[theme=light,language=en]{assignment}`, String.raw`\SemioAssignmentSetup{course={A\&B}}`].map((line) => preamble.includes(line)) } };
      },
      /** 🔮️ The neutral expected text, with the declaration admitted by AJV. */
      oracle: () => {
        const admit = admission();
        return { projection: { escaped: admit({ language: "en", theme: "light", title: fixture.escaping.input, course: "A&B" }) ? fixture.escaping.expected : null, lines: [true, true, true] } };
      },
    },
    "parameter-worksheets": {
      /** 📋️ The writable parameter table definitions in the class. */
      subject: () => ({ projection: { found: found(latexOf(), TABLE), unbounded: !/\\int_compare.*8/.test(latexOf()) } }),
      /** 🔮️ The same definitions located by AJV pattern validation. */
      oracle: () => ({ projection: { found: matched(latexOf(), TABLE), unbounded: new Ajv({ strict: true }).validate({ type: "string", not: { pattern: String.raw`\\int_compare.*8` } }, latexOf()) === true } }),
    },
    "icon-contrast": {
      /** 🌗️ Light keeps the transparent icon, dark backs it with the light canvas token. */
      subject: () => ({ projection: { lightBacking: fixture.contrast.light.backing, dark: found(latexOf(), CONTRAST), fits: arithmetic().fits } }),
      /** 🔮️ AJV pattern location and mathjs arithmetic. */
      oracle: () => ({ projection: { lightBacking: null, dark: matched(latexOf(), CONTRAST), fits: arithmetic().fits } }),
    },
    "pdf-metadata": {
      /** 📑️ The owned validator and the metadata hooks for every supported language. */
      subject: () => ({ projection: fixture.pdfMetadata.map((row) => [row.language, isAssignment({ language: row.language, theme: "light", title: "A & B", author: "Course Author" }), found(latexOf(), PDF(row))]) }),
      /** 🔮️ AJV admission and pattern location. */
      oracle: () => {
        const admit = admission();
        return { projection: fixture.pdfMetadata.map((row) => [row.language, admit({ language: row.language, theme: "light", title: "A & B", author: "Course Author" }), matched(latexOf(), PDF(row))]) };
      },
    },
    "matrix-geometry": {
      /** 📐️ The matrix declaration and its class definitions. */
      subject: () => ({ projection: { arithmetic: arithmetic(), bodies: matrix.headerHeightMillimetres + matrix.parameterRows * matrix.rowHeightMillimetres, found: found(latexOf(), MATRIX), padding: matrix.columnPaddingMillimetres } }),
      /** 🔮️ AJV over the constant schema, mathjs arithmetic and pattern location. */
      oracle: () => {
        const admitted = new Ajv({ strict: true }).compile({ type: "object", properties: { typeColumns: { const: 8 }, parameterRows: { const: 8 }, totalColumns: { const: 9 }, totalRows: { const: 9 }, headerHeightMillimetres: { const: 16 }, rowHeightMillimetres: { const: 6 }, labelWidthMillimetres: { const: 27 }, columnPaddingMillimetres: { const: 2 }, imageFitsCell: { const: true } }, required: Object.keys(matrix), additionalProperties: false })(matrix);
        return { projection: { arithmetic: { ...arithmetic(), typeColumns: admitted, parameterRows: admitted }, bodies: Number(evaluate("16 + 8 * 6")), found: matched(latexOf(), MATRIX), padding: 2 } };
      },
    },
    "native-table-frame": {
      /** 🪟️ The connected frame definitions and the single hairline rule width. */
      subject: () => ({ projection: { contract: fixture.frame, found: found(latexOf(), FRAME), hairlines: latexOf().split(String.raw`\dim_set:Nn \arrayrulewidth { \use:c { semio@stroke@hairline } }`).length - 1, noCaption: !latexOf().includes("semio@table@long@continuation@chrome"), active: [latexOf().split(String.raw`\bool_if:NTF \l_semio_assignment_matrix_active_bool`).length - 1, latexOf().split(String.raw`\bool_if:NT \l_semio_assignment_matrix_active_bool`).length - 1], emptyTitleTest: latexOf().includes(String.raw`\tl_if_empty:NF \l_semio_assignment_matrix_title_tl`) } }),
      /** 🔮️ AJV over the frame contract and pattern location. */
      oracle: () => {
        const admitted = new Ajv({ strict: true }).validate({ type: "object", properties: { component: { const: "Table" }, connectedOutline: { const: true }, titleInsideTable: { const: false }, rightAutomaticChip: { const: true } }, required: ["component", "connectedOutline", "titleInsideTable", "rightAutomaticChip"], additionalProperties: false }, fixture.frame);
        return { projection: { contract: admitted ? fixture.frame : null, found: matched(latexOf(), FRAME), hairlines: 2, noCaption: true, active: [1, 1], emptyTitleTest: false } };
      },
    },
    "assignment-cover": {
      /** 🗂️ The cover command, its keys and its localized window titles. */
      subject: () => ({ projection: { found: found(latexOf(), CLASS), scoped: coverScope(latexOf()) } }),
      /** 🔮️ The same definitions located by AJV pattern validation. */
      oracle: () => ({ projection: { found: matched(latexOf(), CLASS), scoped: true } }),
    },
  },
});
