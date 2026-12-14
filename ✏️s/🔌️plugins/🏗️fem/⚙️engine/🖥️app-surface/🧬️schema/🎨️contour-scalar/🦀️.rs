//! 🎨️ The scalar a FEM results window paints as contour colours.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum ContourScalar {
    #[default]
    #[dsl(key = "vonMises")]
    VonMises,
    #[dsl(key = "principal1")]
    Principal1,
    #[dsl(key = "principal2")]
    Principal2,
    #[dsl(key = "principal3")]
    Principal3,
    #[dsl(key = "maxShear")]
    MaxShear,
    #[dsl(key = "principalAngle")]
    PrincipalAngle,
}

impl ContourScalar {
    /// 🎨️ Every selectable contour scalar, in the order the results panel offers them.
    pub const ALL: [ContourScalar; 6] = [Self::VonMises, Self::Principal1, Self::Principal2, Self::Principal3, Self::MaxShear, Self::PrincipalAngle];

    /// 🔑️ The wire spelling, equal to the JSON-schema enum value and the select option value.
    pub const fn key(self) -> &'static str {
        match self {
            Self::VonMises => "vonMises",
            Self::Principal1 => "principal1",
            Self::Principal2 => "principal2",
            Self::Principal3 => "principal3",
            Self::MaxShear => "maxShear",
            Self::PrincipalAngle => "principalAngle",
        }
    }

    /// 🧮️ The engine scalar the nodal averaging recovers for this contour.
    pub const fn stress_scalar(self) -> semio_s_fem_analyses::StressScalar {
        match self {
            Self::VonMises => semio_s_fem_analyses::StressScalar::VonMises,
            Self::Principal1 => semio_s_fem_analyses::StressScalar::Principal1,
            Self::Principal2 => semio_s_fem_analyses::StressScalar::Principal2,
            Self::Principal3 => semio_s_fem_analyses::StressScalar::Principal3,
            Self::MaxShear => semio_s_fem_analyses::StressScalar::MaxShear,
            Self::PrincipalAngle => semio_s_fem_analyses::StressScalar::PrincipalAngle,
        }
    }

    /// 📐️ The unit the legend appends to this scalar's values: stresses in pascal, the principal angle in degrees.
    pub const fn unit(self) -> &'static str {
        match self {
            Self::PrincipalAngle => "°",
            _ => "Pa",
        }
    }
}

impl TryFrom<&str> for ContourScalar {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::ALL.into_iter().find(|scalar| scalar.key() == value).ok_or("unknown FEM contour scalar")
    }
}
