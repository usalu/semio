//! ⚡️ One mutation per line: the kind, a space and the payload as canonical JSON.

use crate::schema::mutations::Nest3dMutation;
use protocol::Mutation;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};

/// 📖️ The grammar of this format.
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");

impl protocol::OpText for Nest3dMutation {
    fn parse_op(line: &str) -> Result<Self, TextError> {
        let refused = |e: semio_framework_value::ValueError| TextError::from_value_error(e, TextSpan::at(1, 1));
        let (kind, json) = line.split_once(' ').ok_or_else(|| TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected `kind json`".to_string(), TextSpan::at(1, 1)))?;
        let value = from_json_str::<semio_framework_value::DslValue>(json, JsonMemberPolicy::Reject).map_err(refused)?;
        Self::from_payload_value(kind, value).map_err(refused)
    }

    fn print_op(&self) -> String {
        format!("{} {}", self.descriptor().semantic_kind, to_json_string(&self.payload_value()))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::mutations::KINDS;

    #[test]
    fn text_grammar_lists_every_registered_mutation() {
        let keywords = COMPONENT_GRAMMAR_SEMIO.lines().find_map(|line| line.strip_prefix("keyword = ")).expect("keyword production");
        let kinds: Vec<_> = keywords.split(" / ").map(|word| word.trim_matches('"')).collect();
        assert_eq!(kinds, KINDS);
    }
}
