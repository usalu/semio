exec(open('/private/tmp/claude-501/s/410251243752/scratchpad/edit.py').read())
f='🎚️config/🦀️.rs'
sub(f,"    #[dsl(block)]\n    pub view_aids: RasterViewAids,\n\n}","    #[dsl(block)]\n    pub view_aids: RasterViewAids,\n    /// 📐️ What the Canvas Size and Image Size forms hold before they are applied.\n    #[dsl(block)]\n    pub size_options: RasterSizeOptions,\n\n}")
sub(f,"view_aids:RasterViewAids::default() }","view_aids:RasterViewAids::default(),size_options:RasterSizeOptions::default() }")
sub(f,"    pub view_aids: Option<RasterViewAids>,\n}","    pub view_aids: Option<RasterViewAids>,\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    pub size_options: Option<RasterSizeOptions>,\n}")
sub(f,"        take!(view_aids);\n","        take!(view_aids);\n        take!(size_options);\n")
sub(f,"            view_aids: self.view_aids.clone().unwrap_or_else(|| base.view_aids.clone()),\n","            view_aids: self.view_aids.clone().unwrap_or_else(|| base.view_aids.clone()),\n            size_options: self.size_options.clone().unwrap_or_else(|| base.size_options.clone()),\n")
sub(f,"            view_aids: self.view_aids.as_ref().map(|_| base.view_aids.clone()),\n","            view_aids: self.view_aids.as_ref().map(|_| base.view_aids.clone()),\n            size_options: self.size_options.as_ref().map(|_| base.size_options.clone()),\n")
sub(f,"    SetRecentColors(SetRecentColorsEdit),\n}","    SetRecentColors(SetRecentColorsEdit),\n    #[dsl(key = \"size-options\")]\n    SetSizeOptions(RasterSizeOptions),\n}")
record='''/// ⚓️ The anchors a canvas resize keeps in place, row by row.
pub const RASTER_CANVAS_ANCHORS: [&str; 9] = ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"];
/// 🪄️ The resampling filters an image resize offers.
pub const RASTER_RESAMPLING_FILTERS: [&str; 4] = ["nearest", "bilinear", "bicubic", "lanczos"];

/// 📐️ The Canvas Size and Image Size forms: sides typed against the canvas of `base_width` by `base_height`, the anchor, the
/// filter and whether a side keeps the proportions.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_schema::ArtifactSchema)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.raster.raster.sizeoptions")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterSizeOptions {
    #[state(config)]
    pub base_width: u32,
    #[state(config)]
    pub base_height: u32,
    #[state(config)]
    pub canvas_width: u32,
    #[state(config)]
    pub canvas_height: u32,
    #[state(config)]
    pub image_width: u32,
    #[state(config)]
    pub image_height: u32,
    #[state(config)]
    pub anchor: String,
    #[state(config)]
    pub filter: String,
    #[state(config)]
    pub constrain: bool,
}

impl Default for RasterSizeOptions {
    fn default() -> Self { Self { base_width: 0, base_height: 0, canvas_width: 0, canvas_height: 0, image_width: 0, image_height: 0, anchor: "center".into(), filter: "bicubic".into(), constrain: true } }
}

semio_s_artifact_raster_raster_model::raster_native_default!(RasterSizeOptions);

impl RasterSizeOptions {
    pub fn valid(&self) -> bool {
        [self.base_width, self.base_height, self.canvas_width, self.canvas_height, self.image_width, self.image_height].iter().all(|side| *side <= 16_384)
            && RASTER_CANVAS_ANCHORS.contains(&self.anchor.as_str())
            && RASTER_RESAMPLING_FILTERS.contains(&self.filter.as_str())
    }

    /// 🧾️ The forms as they apply to a `width` by `height` canvas: sides typed against another canvas give way to it.
    pub fn against(&self, width: u32, height: u32) -> Self {
        if self.base_width == width && self.base_height == height {
            return self.clone();
        }
        Self { base_width: width, base_height: height, canvas_width: width, canvas_height: height, image_width: width, image_height: height, ..self.clone() }
    }
}

/// 📐️ Intrinsic dimensions, crop origin and sampling staged for the next image-grid edit.
'''
sub(f,"/// 📐️ Intrinsic dimensions, crop origin and sampling staged for the next image-grid edit.\n",record)
desc='''        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📐️size-options",
            semantic_kind: "set-size-options", display_name: "Set Size Options", emoji: "📐️", aggregate_variant: "SetSizeOptions",
            payload_schema: "🧬️schema/🔣️.json", text_opcode: None, binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];

    fn descriptor'''
sub(f,"    ];\n\n    fn descriptor",desc)
sub(f,"            Self::SetRecentColors(_) => &Self::DESCRIPTORS[13],\n","            Self::SetRecentColors(_) => &Self::DESCRIPTORS[13],\n            Self::SetSizeOptions(_) => &Self::DESCRIPTORS[14],\n")
sub(f,"                if aids.valid() && base.view_aids != *aids { diff.view_aids = Some(aids.clone()); }\n            }\n","                if aids.valid() && base.view_aids != *aids { diff.view_aids = Some(aids.clone()); }\n            }\n            RasterConfigMutation::SetSizeOptions(options) => {\n                if options.valid() && base.size_options != *options { diff.size_options = Some(options.clone()); }\n            }\n")
sub(f,"            RasterConfigMutation::SetViewAids(_) => vec![RasterConfigMutation::SetViewAids(base.view_aids.clone())],\n","            RasterConfigMutation::SetViewAids(_) => vec![RasterConfigMutation::SetViewAids(base.view_aids.clone())],\n            RasterConfigMutation::SetSizeOptions(_) => vec![RasterConfigMutation::SetSizeOptions(base.size_options.clone())],\n")
p='🎚️config/📬️preparation/🦀️.rs'
sub(p,"            Self::SetViewAids(aids)=>aids.valid(),\n","            Self::SetViewAids(aids)=>aids.valid(),\n            Self::SetSizeOptions(options)=>options.valid(),\n")
sub(p,"            Self::SetViewAids(aids)=>swap(aids,&mut post.view_aids),\n","            Self::SetViewAids(aids)=>swap(aids,&mut post.view_aids),\n            Self::SetSizeOptions(options)=>swap(options,&mut post.size_options),\n")
sub('🎚️config/🌱️initialization/🦀️.rs','Mutation::SetViewAids(_)=>"view-aids"','Mutation::SetViewAids(_)=>"view-aids",Mutation::SetSizeOptions(_)=>"size-options"')
s='🎚️config/🧬️schema/'
sub(s+'🦀️.rs',"pub use crate::config::RasterViewAids;\n","pub use crate::config::RasterViewAids;\npub use crate::config::RasterSizeOptions;\n")
sub(s+'🦀️.rs',"    pub view_aids:RasterViewAids,\n}","    pub view_aids:RasterViewAids,\n    #[state(config)]\n    pub size_options:RasterSizeOptions,\n}")
sub(s+'🔗️.graphql',"  viewAids: RasterViewAids! @state(class: CONFIG)\n}","  viewAids: RasterViewAids! @state(class: CONFIG)\n  sizeOptions: RasterSizeOptions! @state(class: CONFIG)\n}\n\ntype RasterSizeOptions {\n  baseWidth: Int! @state(class: CONFIG)\n  baseHeight: Int! @state(class: CONFIG)\n  canvasWidth: Int! @state(class: CONFIG)\n  canvasHeight: Int! @state(class: CONFIG)\n  imageWidth: Int! @state(class: CONFIG)\n  imageHeight: Int! @state(class: CONFIG)\n  anchor: String! @state(class: CONFIG)\n  filter: String! @state(class: CONFIG)\n  constrain: Boolean! @state(class: CONFIG)\n}")
sub(s+'🛰️.proto',"  RasterViewAids view_aids = 18;\n}","  RasterViewAids view_aids = 18;\n  // @state config\n  RasterSizeOptions size_options = 20;\n}\n\nmessage RasterSizeOptions {\n  uint32 base_width = 1;\n  uint32 base_height = 2;\n  uint32 canvas_width = 3;\n  uint32 canvas_height = 4;\n  uint32 image_width = 5;\n  uint32 image_height = 6;\n  string anchor = 7;\n  string filter = 8;\n  bool constrain = 9;\n}")
j=s+'🔣️.json'
sub(j,'"imageGrid",\n    "viewAids"\n  ],','"imageGrid",\n    "viewAids",\n    "sizeOptions"\n  ],')
sub(j,'  "properties": {\n    "viewAids": {','  "properties": {\n    "sizeOptions": {\n      "$ref": "#/$defs/RasterSizeOptions",\n      "x-semio-state": "config"\n    },\n    "viewAids": {')
side='{ "type": "integer", "minimum": 0, "maximum": 16384 }'
props=",\n".join(f'        "{k}": {side}' for k in ["baseWidth","baseHeight","canvasWidth","canvasHeight","imageWidth","imageHeight"])
sub(j,'  "$defs": {\n    "RasterViewAids": {','  "$defs": {\n    "RasterSizeOptions": {\n      "type": "object",\n      "additionalProperties": false,\n      "required": ["baseWidth", "baseHeight", "canvasWidth", "canvasHeight", "imageWidth", "imageHeight", "anchor", "filter", "constrain"],\n      "properties": {\n'+props+',\n        "anchor": { "type": "string", "enum": ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"] },\n        "filter": { "type": "string", "enum": ["nearest", "bilinear", "bicubic", "lanczos"] },\n        "constrain": { "type": "boolean" }\n      }\n    },\n    "RasterViewAids": {')
t=s+'🟦️.ts'
sub(t,"  viewAids:RasterViewAids;\n","  viewAids:RasterViewAids;\n  sizeOptions:RasterSizeOptions;\n")
sub(t,'"pixelSelection", "viewAids"]','"pixelSelection", "viewAids", "sizeOptions"]')
sub(t,"    viewAids:parseRasterViewAids(row.viewAids,`${at}.viewAids`),\n","    viewAids:parseRasterViewAids(row.viewAids,`${at}.viewAids`),\n    sizeOptions:parseRasterSizeOptions(row.sizeOptions,`${at}.sizeOptions`),\n")
p=B+t; q=open(p,encoding='utf-8').read().rstrip('\n')
q+='''

/** 📐️ The Canvas Size and Image Size forms before they are applied. */
export interface RasterSizeOptions {baseWidth:number;baseHeight:number;canvasWidth:number;canvasHeight:number;imageWidth:number;imageHeight:number;anchor:string;filter:string;constrain:boolean}

/** 🧮️ Validates the size forms. */
export function parseRasterSizeOptions(value:unknown,at="$"):RasterSizeOptions {
  const row=rasterRasterConfigGuardClosed(rasterRasterConfigGuardObject(value,at),at,["baseWidth","baseHeight","canvasWidth","canvasHeight","imageWidth","imageHeight","anchor","filter","constrain"]);
  const side=(name:string)=>rasterRasterConfigGuardInteger(row[name],`${at}.${name}`,{minimum:0,maximum:16384});
  return {baseWidth:side("baseWidth"),baseHeight:side("baseHeight"),canvasWidth:side("canvasWidth"),canvasHeight:side("canvasHeight"),imageWidth:side("imageWidth"),imageHeight:side("imageHeight"),anchor:rasterRasterConfigGuardMember(row.anchor,`${at}.anchor`,["topLeft","top","topRight","left","center","right","bottomLeft","bottom","bottomRight"]),filter:rasterRasterConfigGuardMember(row.filter,`${at}.filter`,["nearest","bilinear","bicubic","lanczos"]),constrain:rasterRasterConfigGuardBoolean(row.constrain,`${at}.constrain`)};
}
'''
open(p,'w',encoding='utf-8').write(q)
u='🎚️config/🧪️tests/🔬️unit/'
sub(u+'🦀️.rs',"grid_spacing: 8, ..Default::default() } };","grid_spacing: 8, ..Default::default() }, size_options: crate::config::RasterSizeOptions { base_width: 512, base_height: 256, canvas_width: 640, filter: \"nearest\".into(), constrain: false, ..Default::default() } };")
sub(u+'🟦️.ts',"gridSpacing:32,guides:true,snapping:true}});",'gridSpacing:32,guides:true,snapping:true},sizeOptions:{baseWidth:0,baseHeight:0,canvasWidth:0,canvasHeight:0,imageWidth:0,imageHeight:0,anchor:"center",filter:"bicubic",constrain:true}});')
