E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
def sub(p,a,b):
    t=open(p,encoding='utf8').read(); assert t.count(a)==1,(a,t.count(a)); open(p,'w',encoding='utf8').write(t.replace(a,b))
L=E+'/🗃️session/📮️native-publication/🦀️.rs'
sub(L,'''    pub fn publish_polygon_section(&mut self, section: &mut PolygonSectionSet, keys: &mut [String; SECTION_FACE_LIMIT], grant: Grant) -> Result<Progress, ValueError> {
        self.native.publish_polygon_section(section, keys, grant)
    }

''','')
sub(L,"    pub fn publish_solid_pair(&mut self, pair: &mut [SolidPublication; 2], keys: &mut [String; 2], grant: Grant) -> Result<Progress, ValueError> { self.native.publish_solid_pair(pair, keys, grant) }\n\n",'')
sub(L,"    pub const DEFEATURE_FACE_COUNT: usize = BrepRegistry::DEFEATURE_FACE_COUNT;\n",'')
S=E+'/🧠️brep-session-state/🦀️.rs'
sub(S,'''        Self { session: BrepSession::new() }
    }
}
''','''        Self { session: BrepSession::new() }
    }

    /// 🧮️ Faces of the one rounded-box fillet that defeaturing removes as a whole.
    pub const DEFEATURE_FACE_COUNT: usize = BrepRegistry::DEFEATURE_FACE_COUNT;

    /// 📬️ Publishes every face of a staged polygon section under one grant.
    pub fn publish_polygon_section(&mut self, section: &mut PolygonSectionSet, keys: &mut [String; SECTION_FACE_LIMIT], grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.native.publish_polygon_section(section, keys, grant)
    }

    /// 📬️ Publishes both solids of a staged plane split under one grant.
    pub fn publish_solid_pair(&mut self, pair: &mut [SolidPublication; 2], keys: &mut [String; 2], grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.native.publish_solid_pair(pair, keys, grant)
    }
}
''')
R=E+'/🗃️session/🦀️.rs'
sub(R,'SectionPlan, SECTION_FACE_LIMIT};','SectionPlan, SECTION_FACE_LIMIT};')
