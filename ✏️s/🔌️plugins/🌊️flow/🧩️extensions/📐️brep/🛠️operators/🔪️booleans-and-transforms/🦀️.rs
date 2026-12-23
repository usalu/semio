//! 🔪️ Booleans and transforms: the boolean operation macro with its kernel plan job and the compound cut and transform operators. See [`super`].

use super::*;
use semio_framework_3d_brep_boolean::BooleanRefusal;
use semio_framework_3d_brep_engine::BrepOperation;

// #region 🔖️Booleans
/// ⏱️ BRep set operations retain kernel plans across evaluator turns; mesh modeling jobs use the same domain-neutral scheduler.
macro_rules! boolean_operation {
    ($name:ident, $op:expr) => {
        pub struct $name(pub SessionCapture);
        impl Operator for $name {
            retire_geometry_capture!(0);
            fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
                self.0.with_kernel(|kernel| {
                    let result = kernel.boolean_noticed_sync(&read_geometry(input, "a")?, &read_geometry(input, "b")?, $op).map_err(|error| map_kernel_error(&error))?;
                    Ok(neural_engine::with_notices(channel_output("solid", geometry_dict(kernel, &result.value)?), &result.notices))
                })
            }

            retained_geometry_job!($name);
        }
    };
}

boolean_operation!(Fuse, BooleanOp::Unite);

boolean_operation!(Cut, BooleanOp::Cut);

boolean_operation!(Intersect, BooleanOp::Intersect);

pub struct CompoundCut(pub SessionCapture);

impl Operator for CompoundCut {
    retire_geometry_capture!(0);
    retained_geometry_job!(CompoundCut);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let target = read_geometry(input, "target")?;
            let tools = read_geometry_list(input, "tools")?;
            let result = kernel.run_operation_noticed_sync(BrepOperation::CompoundCut { target, tools }).map_err(|error| map_kernel_error(&error))?;
            let handle = result.value.first().ok_or_else(|| EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()))?;
            Ok(neural_engine::with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &result.notices))
        })
    }
}
// #endregion 🔖️Booleans

// #region 🔖️Transforms
/// 🔢️ The most instances one pattern count admits.
const PATTERN_COUNT_LIMIT: f64 = 4096.0;

/// 🔢️ A pattern count channel as a whole number from 1 to [`PATTERN_COUNT_LIMIT`]; zero, negative, fractional and non-finite
/// values refuse with [`BooleanRefusal::PatternCount`] instead of being truncated.
pub(super) fn read_pattern_count(input: &Dictionary, key: &str) -> Result<usize, EvalError> {
    let value = read_channel_number(input, key)?;
    if value.fract() != 0.0 || !(1.0..=PATTERN_COUNT_LIMIT).contains(&value) {
        return Err(EvalError::InvalidInput(format!("{} ({key} = {value})", BooleanRefusal::PatternCount)));
    }
    Ok(value as usize)
}

geo_operation!(Translate, "geometryOut", |k, i| k.translate(&read_geometry(i, "geometry")?, read_xyz(i, "offset")?), Translate);

geo_operation!(Rotate, "geometryOut", |k, i| k.rotate(&read_geometry(i, "geometry")?, read_xyz(i, "axis")?, read_channel_number(i, "angle")?), Rotate);

geo_operation!(RotateAbout, "geometryOut", |k, i| k.rotate_about(&read_geometry(i, "geometry")?, read_xyz(i, "origin")?, read_xyz(i, "axis")?, read_channel_number(i, "angle")?), RotateAbout);

geo_operation!(Scale, "geometryOut", |k, i| k.scale_axes(&read_geometry(i, "geometry")?, read_xyz(i, "factor")?, read_xyz(i, "center")?), Scale);

geo_operation!(Mirror, "geometryOut", |k, i| k.mirror(&read_geometry(i, "geometry")?, read_xyz(i, "origin")?, read_xyz(i, "normal")?), Mirror);

geo_operation!(CopyShape, "geometryOut", |k, i| k.copy_shape(&read_geometry(i, "geometry")?), Copy);

geo_operation!(LinearPattern, "compound", |k, i| k.linear_pattern(&read_geometry(i, "geometry")?, read_xyz(i, "direction")?, read_channel_number(i, "spacing")?, read_pattern_count(i, "count")?,), LinearPattern);

geo_operation!(CircularPattern, "compound", |k, i| k.circular_pattern(&read_geometry(i, "geometry")?, read_xyz(i, "axis")?, read_pattern_count(i, "count")?,), CircularPattern);

geo_operation!(GridPattern, "compound", |k, i| k.grid_pattern(
    &read_geometry(i, "geometry")?,
    read_xyz(i, "dirX")?,
    read_xyz(i, "dirY")?,
    read_channel_number(i, "spacingX")?,
    read_channel_number(i, "spacingY")?,
    read_pattern_count(i, "countX")?,
    read_pattern_count(i, "countY")?,
), GridPattern);
// #endregion 🔖️Transforms

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
