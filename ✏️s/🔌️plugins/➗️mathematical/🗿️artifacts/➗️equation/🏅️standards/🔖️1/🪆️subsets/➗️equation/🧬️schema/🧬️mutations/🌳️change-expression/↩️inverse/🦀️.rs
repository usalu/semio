//! ↩️ `change-expression` — undo restores BASE's own tree and label allocator.

use crate::EquationSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::ChangeExpression, base: &EquationSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::equation::schema::mutations::change_expression::ChangeExpression>,
{
    if base.equation.expr.kind == payload.expression && base.equation.next_label == payload.next_label {
        return Ok(Vec::new());
    }
    Ok(vec![Op::from(super::ChangeExpression { expression: base.equation.expr.kind.clone(), next_label: base.equation.next_label })])
}
//#endregion 🔖️Inverse
