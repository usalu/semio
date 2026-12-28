//! 🧪️ PDF pages through `importDocument` over the shared cases: the groups join the open drawing in one edit that undo removes, a file of several pages asks which, and refusals are said in both languages.
use super::*;

const LAYERS:&[u8]=include_bytes!("../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️layers.pdf");
const SHAPES:&[u8]=include_bytes!("../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️shapes.pdf");

fn law()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()}
fn command(law:&serde_json::Value,row:&serde_json::Value)->DrawingCommand{
    let file=if row["file"]=="shapes.pdf"{SHAPES}else{LAYERS};
    let payload=if row["content"]==false{String::new()}else{row["source"].as_str().map_or_else(||String::from_utf8(file.to_vec()).unwrap(),str::to_owned)};
    DrawingCommand::ImportDocument(import_document::ImportDocument{payload,name:row["file"].as_str().map(str::to_owned),pages:row["pages"].as_str().map(str::to_owned),x:law["drop"][0].as_f64(),y:law["drop"][1].as_f64(),held_file:(row["held"]==true).then_some(1),page_count:row["pageCount"].as_u64().map(|count|count as usize),..Default::default()})
}
fn children(layer:&DrawingLayerNode)->(Vec<String>,[f64;2]){
    let DrawingLayerNode::Group(group)=layer else{panic!("an imported page is one group")};
    let names=group.children.iter().skip(1).map(|child|semio_s_artifact_draw_drawing_model::layer_base(child).name.to_string_owner()).collect();
    let transform=&semio_s_artifact_draw_drawing_model::layer_base(layer).transform;
    (names,[transform.x,transform.y])
}

#[semio_framework_async_macros::async_test]
async fn pdf_pages_join_the_open_drawing_and_refusals_are_said(){
    let law=law();
    for row in law["cases"].as_array().unwrap(){
        for locale in [semio_ui_locale::Locale::En,semio_ui_locale::Locale::De]{
            let (mut app,mut meta)=inline_selection_app().await;
            let view=meta.view_state.as_deref().cloned().expect("window view");
            meta.view_state=Some(ViewModel{locale,..view}.into());
            let before=app.snapshot().unwrap();
            let (_,receipt)=settled(&mut app,command(&law,row),&meta).await;
            let after=app.snapshot().unwrap();
            let added=after.layers.iter().skip(before.layers.len()).map(children).collect::<Vec<_>>();
            let expected=row["groups"].as_array().unwrap().iter().map(|group|(group["children"].as_array().unwrap().iter().map(|name|name.as_str().unwrap().to_owned()).collect::<Vec<_>>(),[group["at"][0].as_f64().unwrap(),group["at"][1].as_f64().unwrap()])).collect::<Vec<_>>();
            assert_eq!(added,expected,"{}",row["id"]);
            assert!(!receipt.effects.iter().any(|effect|matches!(effect,Effect::LoadOperationDocument{..})),"the drawing stays open: {}",row["id"]);
            let asked=receipt.effects.iter().filter_map(|effect|match effect{Effect::OpenDialog{dialog_id,args:Some(args),..}=>Some((dialog_id.as_str(),args.get("pageCount").and_then(|value|value.as_f64()),args.get("pages").and_then(|value|value.as_str()),args.get("heldFile").and_then(|value|value.as_f64()),args.get("payload").is_some())),_=>None}).collect::<Vec<_>>();
            let question=row["dialog"].as_object().map(|dialog|("importPdfPages",dialog["pageCount"].as_f64(),dialog["pages"].as_str(),Some(1.0),false));
            assert_eq!(asked,question.into_iter().collect::<Vec<_>>(),"{}",row["id"]);
            let requested=receipt.effects.iter().filter_map(|effect|match effect{Effect::RequestFileOpen{args:Some(args),..}=>Some((args.get("pages").and_then(|value|value.as_str()),args.get("heldFile").and_then(|value|value.as_f64()))),_=>None}).collect::<Vec<_>>();
            assert_eq!(requested,row["request"].as_object().map(|request|(request["pages"].as_str(),Some(1.0))).into_iter().collect::<Vec<_>>(),"{}",row["id"]);
            let language=if locale==semio_ui_locale::Locale::De{"de"}else{"en"};
            let notices=receipt.effects.iter().filter_map(|effect|match effect{Effect::Notify{message}=>Some(message.clone()),_=>None}).collect::<Vec<_>>();
            assert_eq!(notices,row["notice"][language].as_str().map(str::to_owned).into_iter().collect::<Vec<_>>(),"{}",row["id"]);
            artifact_laws::close_registered_fixture_app(&mut app.0,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,app.1.cx()).expect("original caller paid app close");
            retire_owned_fixture_view(meta);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn one_undo_removes_every_imported_page(){
    let law=law();
    let (mut app,_)=inline_selection_app().await;
    let before=app.snapshot().unwrap().layers.len();
    artifact_laws::assert_undo_redo_round_trip(&mut app.0,command(&law,&law["cases"][0]),|app|app.snapshot().unwrap().layers.len(),before,before+2,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;
    artifact_laws::close_registered_fixture_app(&mut app.0,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,app.1.cx()).expect("original caller paid app close");
}
