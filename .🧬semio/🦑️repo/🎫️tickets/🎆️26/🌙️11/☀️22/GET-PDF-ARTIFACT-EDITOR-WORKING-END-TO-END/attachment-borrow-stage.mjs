import {readFileSync} from "node:fs";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs";
const source=readFileSync(file,"utf8");
const before=`        let PdfObject::Stream { dict: stream_dict, data, .. } = self.source.deref(&stream_ref) else { return None };
        self.source.record_role(&stream_ref, PdfStreamRoleValue::AttachmentBytes { bytes: data.to_vec_owner() });`;
const after=`        let mut stream = None;
        let mut read = |object: Option<&PdfObject>| {
            if let Some(PdfObject::Stream { dict, data, .. }) = object {
                stream = Some((dict.clone(), data.to_vec_owner()));
            }
        };
        if let Some(reference) = stream_ref.as_ref() { self.source.inspect(reference, &mut read); } else { read(Some(&stream_ref)); }
        let (stream_dict, data) = stream?;
        self.source.record_role(&stream_ref, PdfStreamRoleValue::AttachmentBytes { bytes: data.clone() });`;
const tail=`            data: data.to_vec_owner(),`;
const start=source.indexOf("pub fn lift_embedded_file(");const end=source.indexOf("    /// 🎬 Lifts an action",start);if(start<0||end<0)throw Error("function anchors");let part=source.slice(start,end);if(part.split(before).length!==2||part.split(tail).length!==2)throw Error("body anchors changed");part=part.replace(before,after).replace(tail,"            data,");if(!part.includes("dict_get(&stream_dict, \"Params\")")||!part.includes("dict_name(&stream_dict, \"Subtype\")")||!part.includes("self.source.record_role(&stream_ref"))throw Error("metadata or role lost");console.log("candidate generated in memory; exact anchors and metadata retained");
