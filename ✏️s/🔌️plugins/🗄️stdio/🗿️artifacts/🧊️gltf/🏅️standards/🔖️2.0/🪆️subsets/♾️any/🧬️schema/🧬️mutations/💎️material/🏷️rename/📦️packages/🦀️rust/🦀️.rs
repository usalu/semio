//! 🧾️ mut-any-11 of `semio-s-artifact-stdio-gltf-mutations` — a path-preserving carve of the artifact root mounts.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v2_0 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                    #[path = "."]
                    pub mod mutations {
                        #[path = "../../🦀️.rs"]
                        pub mod change_material_name;
                        #[path = "../../../🎨️change-base-color/🦀️.rs"]
                        pub mod change_material_base_color;
                        #[path = "../../../🪩️change-metallic-roughness/🦀️.rs"]
                        pub mod change_material_metallic_roughness;
                        #[path = "../../../💡️change-emissive/🦀️.rs"]
                        pub mod change_material_emissive;
                        #[path = "../../../✂️change-alpha-cutoff/🦀️.rs"]
                        pub mod change_material_alpha_cutoff;
                        #[path = "../../../🧵️change-texture/🦀️.rs"]
                        pub mod change_material_texture;
                        #[path = "../../../🏔️change-normal-scale/🦀️.rs"]
                        pub mod change_material_normal_scale;
                        #[path = "../../../🌘️change-occlusion-strength/🦀️.rs"]
                        pub mod change_material_occlusion_strength;
                        #[path = "../../../🧩️change-extensions/🦀️.rs"]
                        pub mod change_material_extensions;
                        #[path = "../../../🌫️change-alpha/🦀️.rs"]
                        pub mod change_material_alpha_mode;
                        #[path = "../../../🪞️change-sides/🦀️.rs"]
                        pub mod change_material_double_sided;
                        #[path = "../../../../🎨️texture/📝️change/🦀️.rs"]
                        pub mod change_texture;
                        #[path = "../../../../🎛️sampler/📝️change/🦀️.rs"]
                        pub mod change_sampler;
                        #[path = "../../../../🖼️image/📝️change/🦀️.rs"]
                        pub mod change_image;
                        #[path = "../../../../🎥️camera/📝️change/🦀️.rs"]
                        pub mod change_camera;
                        #[path = "../../../../🎞️animation/🏷️rename/🦀️.rs"]
                        pub mod change_animation_name;
                        #[path = "../../../../🎞️animation/🛤️change-channel/🦀️.rs"]
                        pub mod change_animation_channel;
                        #[path = "../../../../🎞️animation/➕️track/🦀️.rs"]
                        pub mod change_animation_track;
                        #[path = "../../../../🎞️animation/📈️change-sampler/🦀️.rs"]
                        pub mod change_animation_sampler;
                        #[path = "../../../../🦴️skin/📝️change/🦀️.rs"]
                        pub mod change_skin;
                        #[path = "../../../../📐️accessor/🏷️rename/🦀️.rs"]
                        pub mod change_accessor_name;
                        #[path = "../../../../🪟️buffer-view/🏷️rename/🦀️.rs"]
                        pub mod change_buffer_view_name;
                        #[path = "../../../../💿️buffer/📎️append-bytes/🦀️.rs"]
                        pub mod append_buffer_bytes;
                        #[path = "../../../../💿️buffer/✂️remove-bytes/🦀️.rs"]
                        pub mod remove_buffer_bytes;
                        #[path = "../../../../🎬️scene/🏷️rename/🦀️.rs"]
                        pub mod change_scene_name;
                    }
                    #[path = "."]
                    pub mod modules {
                        #[path = "."]
                        pub mod mutation_support {
                            pub use semio_s_artifact_stdio_gltf_mutations_add_required::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation;
                            pub use semio_s_artifact_stdio_gltf_mutations_add_required::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry;
                            pub use semio_s_artifact_stdio_gltf_mutations_add_required::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level;
                            pub use semio_s_artifact_stdio_gltf_mutations_add_required::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections;
                        }
                    }
                }
            }
        }
    }
}
