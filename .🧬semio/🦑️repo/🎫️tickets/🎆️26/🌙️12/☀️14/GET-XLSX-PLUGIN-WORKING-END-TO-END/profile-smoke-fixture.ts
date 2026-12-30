/** 📚 Reuses the independently packaged neutral Strict and Transitional workbook fixtures. */
import { budgetWorkbook, strictWorkbook } from "../../../🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/e2e-fixture.ts";
export const profileFixture = (strict: boolean) => strict ? strictWorkbook() : budgetWorkbook();
