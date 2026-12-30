from pathlib import Path
import json,os
changes={}
def get(p):
 p=Path(p);return changes[p] if p in changes else p.read_text()
def put(p,s):changes[Path(p)]=s
def replace(p,a,b):
 s=get(p);assert s.count(a)==1,(str(p),a[:70],s.count(a));put(p,s.replace(a,b))
sourcing=Path('✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any')
rich=sourcing/'🧬️schema/🧾️domain/🧊️rich.rs'
old='''pub fn preview_subject(kind: &ObjectKind) -> String {
    format!("{}/{}", kind.id, displayed_representation(kind).map_or("", |representation| representation.id.as_str()))
}'''
new='''fn preview_subject_parts(object: &str, representation: Option<&str>) -> String {
    let representation = representation.unwrap_or("");
    format!("{}:{}{}:{}", object.len(), object, representation.len(), representation)
}

/// 🏷️ The exact object and representation shown in this preview.
pub fn preview_subject(kind: &ObjectKind) -> String {
    preview_subject_parts(&kind.id, displayed_representation(kind).map(|representation| representation.id.as_str()))
}'''
replace(rich,old,new)
s=get(rich);s+='''
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/preview-subject.rs"]
mod preview_subject_tests;
''';put(rich,s)
fixture={"cases":[{"object":"a/b","representation":"c","subject":"3:a/b1:c"},{"object":"a","representation":"b/c","subject":"1:a3:b/c"},{"object":"é","representation":"x","subject":"2:é1:x"},{"object":"a","representation":None,"subject":"1:a0:"}]}
put(sourcing/'🧬️schema/🧾️domain/🧪️tests/🔬️unit/preview-subject.json',json.dumps(fixture,ensure_ascii=False,indent=2)+'\n')
test=r'''//! 🎯️ Preview subjects distinguish exact UTF-8 object and representation identities.
use super::*;

#[test]
fn subject_boundaries_are_unambiguous() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("preview-subject.json")).unwrap();
    let mut subjects = std::collections::BTreeSet::new();
    for case in fixture["cases"].as_array().unwrap() {
        let value = preview_subject_parts(case["object"].as_str().unwrap(), case["representation"].as_str());
        assert_eq!(value, case["subject"].as_str().unwrap());
        assert!(subjects.insert(value));
    }
}
'''
put(sourcing/'🧬️schema/🧾️domain/🧪️tests/🔬️unit/preview-subject.rs',test)
ui=Path('🧰️framework/🔨️modules/🖱️ui/🧬️contract')
basic=ui/'🧩️component/🎨️basic-widget-props/🦀️.rs';replace(basic,'    pub asset_selection_id: crate::UiText,\n}', '    pub asset_selection_id: crate::UiText,\n    pub preview_subject: crate::UiText,\n}')
fields=ui/'🧩️component/🧾️fields/🦀️.rs';replace(fields,'4 => asset_selection_id: UiText });','4 => asset_selection_id: UiText, 5 => preview_subject: UiText });')
limits=ui/'🛡️limits/📏️document-limits-and-text-estimates/🦀️.rs';replace(limits,'target.asset_selection_id.len()).sum::<usize>()','target.asset_selection_id.len() + target.preview_subject.len()).sum::<usize>()')
schema=ui/'🧬️schema/🟦️projection/🧬️schema/🔣️.json';replace(schema,'assetSelectionId: string };','assetSelectionId: string, previewSubject: string };')
generated=Path('🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts');replace(generated,'assetSelectionId: string };','assetSelectionId: string, previewSubject: string };')
decoder=ui/'🧵️retained/📦️wire/🧾️typed/🟦️.ts';replace(decoder,'["subjectDomain", "assetDomain", "subjectId", "assetId", "assetSelectionId"]','["subjectDomain", "assetDomain", "subjectId", "assetId", "assetSelectionId", "previewSubject"]');replace(decoder,'assetSelectionId: text(v.assetSelectionId) });','assetSelectionId: text(v.assetSelectionId), previewSubject: text(v.previewSubject) });')
editor=sourcing/'✏️editor/🧩️sourcing-app/🦀️.rs'
replace(editor,'    children.extend(render_photo_caption(row, selected_images, view.locale)?);','    let target_subject = crate::editor::sourcing::commands::import_attachment::object(snapshot, &row.id).ok().map(|kind| semio_s_artifact_sourcing_curation_scene::domain::preview_subject(&kind));\n    children.extend(render_photo_caption(row, selected_images, view.locale, target_subject.as_deref())?);')
replace(editor,'fn render_photo_caption(row: &crate::ObjectKindExtra, selected_images: &[String], locale: semio_plugin::Locale) ->','fn render_photo_caption(row: &crate::ObjectKindExtra, selected_images: &[String], locale: semio_plugin::Locale, preview_subject: Option<&str>) ->')
old='''    props.capture_destinations.try_push(ui::CaptureDestination {
        subject_domain: text(SOURCING_ROWS_DOMAIN)?,
        asset_domain: text(SOURCING_IMAGES_DOMAIN)?,
        subject_id: text(&row.id)?,
        asset_id: text(&photo.id)?,
        asset_selection_id: text(selected_image)?,
    }).map_err(refused)?;'''
new='''    if let Some(preview_subject) = preview_subject.and_then(UiText::try_from_str) {
        props.capture_destinations.try_push(ui::CaptureDestination {
            subject_domain: text(SOURCING_ROWS_DOMAIN)?,
            asset_domain: text(SOURCING_IMAGES_DOMAIN)?,
            subject_id: text(&row.id)?,
            asset_id: text(&photo.id)?,
            asset_selection_id: text(selected_image)?,
            preview_subject,
        }).map_err(refused)?;
    }'''
replace(editor,old,new)
etest=sourcing/'✏️editor/🧩️sourcing-app/details-selection-test.rs';replace(etest,'render_photo_caption(row, &selected, locale).unwrap()','render_photo_caption(row, &selected, locale, None).unwrap()')
ef=sourcing/'✏️editor/🧩️sourcing-app/details-selection.json';d=json.loads(get(ef));d['captureDestinationFields'].append('previewSubject');put(ef,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
registry=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📷️capture-destination')
replace(registry/'🟦️.ts','!text(target.assetSelectionId)) return','!text(target.assetSelectionId) || !text(target.previewSubject)) return')
f=registry/'cases.json';d=json.loads(get(f));d['a']['previewSubject']='8:object-a0:';d['b']['previewSubject']='8:object-b0:';put(f,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
wirefixture=ui/'🧵️retained/📦️wire/🧪️tests/🧫️fixtures/🧾️typed/🔣️.json';s=get(wirefixture);old='"assetSelectionId": "opaque-a"';assert s.count(old)==2;s=s.replace(old,old+', "previewSubject": "8:object-a0:"');put(wirefixture,s)
wiretest=ui/'🧵️retained/📦️wire/🧾️typed/🧪️tests/🧪️typednodefields-preflights-every-capture-before-transfer-under-private-r/🟦️.ts';replace(wiretest,'"subjectId", "assetId", "assetSelectionId"];','"subjectId", "assetId", "assetSelectionId", "previewSubject"];')
owner=registry.parent.parent/'🏛️ShellHost/📷️current-view-owner/🟦️.ts';replace(owner,'target: Readonly<{ objectId: string; photoId: string; photoSelectionId: string }>', 'target: Readonly<{ objectId: string; photoId: string; photoSelectionId: string; previewSubject: string }>');replace(owner,'expected.photoId !== target.photoId) return null;', 'expected.photoId !== target.photoId || expected.subject !== target.previewSubject) return null;')
for p in [owner.parent/'owned-selection.test.ts', owner.parent/'🧪️tests/🟦️.test.ts']:
 s=get(p);n=s.count('photoSelectionId: ');assert n>=1,(p,n)
 import re
 s,n=re.subn(r'(photoSelectionId: "[^"]+")(\s*})',r'\1, previewSubject: "subject"\2',s);assert n>=1,(p,n);put(p,s)
helper=registry.parent.parent/'🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/capture-selection-query.ts'
if helper.exists():replace(helper,'"subjectId", "assetId", "assetSelectionId"] as const;','"subjectId", "assetId", "assetSelectionId", "previewSubject"] as const;')
if os.getenv('CURRENT_VIEW_SUBJECT_APPLY')=='1':
 for p,s in changes.items():p.write_text(s)
print(f'current-view subject batch validated: {len(changes)} files')
