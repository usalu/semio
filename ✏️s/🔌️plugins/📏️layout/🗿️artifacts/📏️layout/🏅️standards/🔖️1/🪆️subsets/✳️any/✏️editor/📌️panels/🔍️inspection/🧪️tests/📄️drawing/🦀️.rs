//! 🧪️ The inspector draws and reads no page Drawing: it offers no artboard fields, keeps the copy control disabled and clears a page Drawing through the destructive `clearPageDrawing` command.
use super::*;
#[test]
fn page_drawing_controls_never_read_the_child_and_clear_through_the_command(){
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let transport:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();let member:semio_s_artifact_layout_layout_model::LayoutDrawingMember=semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let mut snapshot=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();snapshot.background_drawing=Some(member.clone());snapshot.pages[0].background_drawing=Some(member);
    for locale in fixture["locales"].as_array().unwrap(){
        let view=semio_plugin::ViewModel::new(semio_ui_locale::Locale::from_language_tag(locale.as_str().unwrap()).unwrap(),semio_ui_locale::Terminology::Native);
        let labels=crate::terminology::layout_labels(&view);
        let config=LayoutWindowConfig{active_page_id:snapshot.pages[0].id.clone(),..Default::default()};
        let node=render(&snapshot,&config,&LayoutInteractionSnapshot::default(),labels,&semio_plugin::TreeWindows::for_body(&view,LAYOUT_PLAY_BODY_INSPECTION)).unwrap();
        let (mut pending,mut copy,mut clear)=(vec![&node],0,0);
        while let Some(row)=pending.pop(){
            let key=row.key.as_str();
            assert!(!fixture["absentRows"].as_array().unwrap().iter().any(|absent|key.starts_with(absent.as_str().unwrap())),"the inspector offers no artboard row {key}");
            if key=="layout-play-inspector.patchPage.copyDocumentDrawing.input"{assert!(row.disabled);assert!(row.bindings.is_empty());copy+=1;}
            if key==format!("layout-play-inspector.{}.input",fixture["clearCommand"].as_str().unwrap()){assert!(!row.disabled);assert_eq!(row.bindings.len(),1);clear+=1;}
            pending.extend(row.children.iter());
        }
        assert_eq!((copy,clear),(1,1));
        let json=semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(json.contains(fixture["clearCommand"].as_str().unwrap()));
        assert!(json.contains(labels.drawing_copy_unavailable.as_str()));
        assert!(json.contains(labels.clear_page_drawing.as_str()));
    }
}
