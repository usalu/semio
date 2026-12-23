//! ↩️ Inverse of `set-parameter-spec`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::set_parameter_spec;
use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::remove_parameter_spec;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::keyed;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::SetParameterSpec, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::RemoveParameterSpec>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(vec![match keyed(&base.rule.parameters, &payload.parameter.name) {
        Some(old) => set_parameter_spec(old.clone()),
        None => remove_parameter_spec(payload.parameter.name.clone()),
    }])
}
//#endregion 🔖️Inverse
