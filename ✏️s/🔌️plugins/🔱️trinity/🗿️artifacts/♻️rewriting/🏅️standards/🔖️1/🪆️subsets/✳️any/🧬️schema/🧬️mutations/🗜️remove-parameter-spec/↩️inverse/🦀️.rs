//! ↩️ Inverse of `remove-parameter-spec`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::set_parameter_spec;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::keyed;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::RemoveParameterSpec, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(keyed(&base.rule.parameters, &payload.name).map(|old| set_parameter_spec(old.clone())).into_iter().collect())
}
//#endregion 🔖️Inverse
