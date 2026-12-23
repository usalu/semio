//! ☝️ Operators without a staged job: each is admitted as one announced, cancellable call of its own evaluation, so none answers inside the turn that asked for it.

/// 🧱️ Declares an operator that runs as one announced call.
macro_rules! direct_operator {
    ($(#[$meta:meta])* $name:ident, |$input:ident| $body:expr) => {
        $(#[$meta])*
        pub struct $name;
        impl neural_engine::Operator for $name {
            fn evaluate(&self, $input: &neural_engine::Dictionary) -> Result<neural_engine::Dictionary, neural_engine::EvalError> {
                $body
            }
            fn step_plan(&self, input: neural_engine::Dictionary, grant: semio_framework_value::RetainedCloneGrant) -> Result<(neural_engine::OperatorPlanAdmission, semio_framework_value::RetainedCloneProgress), (neural_engine::EvalError, neural_engine::Dictionary)> {
                neural_engine::admit_direct(Box::new($name), input, grant)
            }
            fn next_plan_copy_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
            fn next_plan_capacity_byte_demand(&self, _: &neural_engine::Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(neural_engine::direct_route_bytes(size_of::<Self>())) }
            fn next_plan_release_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
            fn next_plan_depth_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
        }
    };
}
pub(crate) use direct_operator;
