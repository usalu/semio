use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

pub fn dense_viewport_workbook(rows: u32, columns: &str, prefix: &str, shared: bool) -> XlsxWorkbook {
    let mut workbook = XlsxWorkbook::default();
    let mut cells = Vec::with_capacity(rows as usize * columns.len());
    for row in 1..=rows {
        for (column, letter) in columns.chars().enumerate() {
            let value = if shared {
                let index = workbook.shared_strings.len();
                workbook.shared_strings.push(format!("{prefix}{row} · {letter}"));
                XlsxCellValue::SharedString(index)
            } else {
                XlsxCellValue::Number(f64::from(row + column as u32))
            };
            cells.push(XlsxCell { row, col: column as u32, value });
        }
    }
    workbook.sheets.push(XlsxSheet { name: "Calc".into(), cells });
    workbook
}
