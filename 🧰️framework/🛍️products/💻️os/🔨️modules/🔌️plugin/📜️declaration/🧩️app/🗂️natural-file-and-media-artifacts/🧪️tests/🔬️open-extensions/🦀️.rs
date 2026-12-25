use super::*;

const CODEC: NaturalFileCodec = NaturalFileCodec { format_kind: "s.stdio.idf@25.2", extension: ".idf", media_type: "text/plain", binary: true };

#[test]
fn further_open_extensions_are_one_hidden_argument_of_the_open_command_only() {
    let [save, open] = natural_file_command_definitions(CODEC);
    let extended = with_natural_open_extensions(open.clone(), &[".epjson", ".gbxml", ".xml"]);
    assert_eq!(extended.args.len(), open.args.len() + 1);
    let argument = extended.args.iter().find(|argument| argument.id == "openExtensions").expect("openExtensions");
    assert_eq!(argument.default.as_ref().and_then(semio_framework_value::DslValue::as_str), Some(".epjson,.gbxml,.xml"));
    assert_eq!(argument.presentation, Some(ArgPresentation::Hidden));
    assert!(save.args.iter().all(|argument| argument.id != "openExtensions"));
    assert_eq!(with_natural_open_extensions(open.clone(), &[]), open);
}
