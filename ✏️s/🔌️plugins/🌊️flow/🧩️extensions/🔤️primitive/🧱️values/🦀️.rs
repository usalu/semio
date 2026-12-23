//! 🧱️ Value operators: number, integer, text, boolean, image, empty and the named variable relay.

use crate::declaration::{declare, invalid, number_default, port, tagged, text_default};
use flow_extension_sdk::authoring::{boolean, number, outputs, read_boolean, read_integer, read_number, read_text, text};
use neural_engine::{channel_output, Atom, ChannelSpec, Dictionary, EvalError, OperatorImpl, OperatorInfo, Registry, Value};

flow_extension_sdk::immediate_operator!(
    /// 🔢️ Emits a number.
    Number, |input| { let value = number(read_number(input, "value")?)?; Ok(outputs([("number", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🔟️ Emits a whole number.
    Integer, |input| { let value = read_integer(input, "value")?; Ok(outputs([("integer", tagged("number", [("value", Atom::Integer(value))]))])) }
);

flow_extension_sdk::immediate_operator!(
    /// 📝️ Emits a text.
    Text, |input| { let value = text(read_text(input, "value")?); Ok(outputs([("text", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// ☑️ Emits a boolean.
    Boolean, |input| { let value = boolean(read_boolean(input, "value")?); Ok(outputs([("boolean", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🖼️ Emits an image from its data URL.
    Image, |input| {
        let url = read_text(input, "dataUrl")?;
        Ok(outputs([("image", tagged("image", [("dataUrl", Atom::String(url.into()))]))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🕳️ Emits the explicit empty value.
    Empty, |_input| Ok(outputs([("empty", tagged("empty", []))]))
);

flow_extension_sdk::immediate_operator!(
    /// 🔣️ Forwards a named dictionary channel unchanged.
    VariableRelay, |input| {
        let name = read_text(input, "name")?;
        let schema = read_text(input, "schema").unwrap_or("dictionary");
        let payload = input.get(name).and_then(Value::as_dictionary).ok_or_else(|| EvalError::MissingInput(name.into()))?;
        if let Some(actual) = payload.schema() {
            if actual != schema { return Err(invalid(format!("expected schema {schema}, got {actual}"))); }
        }
        Ok(channel_output(name, payload.clone()))
    }
);

/// 📦️ Registers the value operators.
pub(crate) fn register(registry: &mut Registry) {
    let value = |types: &[&str]| port(["V", "Val", "value", "Value"], types);
    declare(registry, ["primitive.number", "Number", "Num", "🔢️", "Values", "A decimal number"], vec![value(&["number"]).with_default(number_default(0.0))], vec![port(["N", "Num", "number", "Number"], &["number"])], Number);
    declare(registry, ["primitive.integer", "Integer", "Int", "🔟️", "Values", "A whole number"], vec![value(&["number"]).with_default(number_default(0.0))], vec![port(["I", "Int", "integer", "Integer"], &["number"])], Integer);
    declare(registry, ["primitive.text", "Text", "Txt", "📝️", "Values", "A piece of text"], vec![value(&["text"]).with_default(text_default(""))], vec![port(["T", "Txt", "text", "Text"], &["text"])], Text);
    declare(registry, ["primitive.boolean", "Boolean", "Bool", "☑️", "Values", "True or false"], vec![value(&["boolean"]).with_default(tagged("boolean", [("value", Atom::Boolean(false))]))], vec![port(["B", "Boo", "boolean", "Boolean"], &["boolean"])], Boolean);
    declare(registry, ["primitive.image", "Image", "Img", "🖼️", "Values", "An image from its address"], vec![port(["U", "URL", "dataUrl", "Data URL"], &["text"]).with_default(text_default(""))], vec![port(["I", "Img", "image", "Image"], &["image"])], Image);
    declare(registry, ["primitive.empty", "Empty", "Nil", "🕳️", "Values", "An explicit empty value"], vec![], vec![port(["E", "Empt", "empty", "Empty"], &["empty"])], Empty);
    registry.register_operator(
        OperatorInfo { id: "primitive.variable".into(), extension: "primitive".into(), name: "Variable".into(), abbreviation: "Var".into(), icon: "emoji:🔣️".into(), summary: "Passes a named typed value through".into(), inputs: vec![ChannelSpec::wildcard()], outputs: vec![ChannelSpec::wildcard()], group: vec!["Values".into()], ..Default::default() },
        vec![OperatorImpl { schemas: vec![], operator: Box::new(VariableRelay) }],
        &[],
    );
}
