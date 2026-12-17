    /// 🌉️ Transfers a completed staged SVG document into Drawing import while retaining metadata and refused roots.
    pub fn from_svg_xml_input(input:&mut semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::SvgXmlInput,document:&mut Option<semio_s_artifact_stdio_svg::schema::snapshot::SvgDocument>,id:&str)->Result<Self,String> {
        if id.is_empty(){return Err("SVG import needs a document id".into());}
        if document.is_some(){return Err("SVG document handoff slot is occupied".into());}
        *document=Some(input.take_bound()?);
        Self::from_svg_root(&mut document.as_mut().expect("bound SVG document is present").root,id)
    }
