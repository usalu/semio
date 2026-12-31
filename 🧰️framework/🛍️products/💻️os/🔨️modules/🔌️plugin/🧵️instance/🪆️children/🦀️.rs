//! 👶️ Instance component of the plugin SDK: child composition.

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as vcs;
extern crate semio_os_kernel as pack;

#[path = "📥️staging/⏪️time-travel/🦀️.rs"]
pub mod children_time_travel;
#[path = "📥️staging/⏯️tool-run/🦀️.rs"]
pub mod children_tool_run;
#[path = "📥️staging/📨️dispatch/🦀️.rs"]
pub mod children_dispatch;
#[path = "📥️staging/🔌️plugin-app-impl/🦀️.rs"]
pub mod children_plugin_app_impl;
#[path = "📥️staging/🖼️render/🦀️.rs"]
pub mod children_render;
#[path = "📥️staging/🚪️ingress/🦀️.rs"]
pub mod children_ingress;
#[path = "📥️staging/🤝️group/🦀️.rs"]
pub mod children_group;
#[path = "📥️staging/🧵️instance-root/🦀️.rs"]
pub mod children_instance_root;
#[cfg(any(test, feature = "artifact-app-testing"))]
#[path = "📥️staging/🪆️child-test-view/🦀️.rs"]
pub mod children_child_test_view;
#[path = "📥️staging/🧱️components/🦀️.rs"]
pub mod children_components;
/// 📍️ Original-owned scoped child query frame.
#[path = "📍️query-frame/🦀️.rs"]
pub mod children_query_frame;


/// 📖️ Original-funded root snapshot read.
#[path = "📍️query-frame/📖️root-read.rs"]
pub mod children_root_read;

#[path = "📍️query-frame/📄️paged-query.rs"]
pub mod children_paged_query;

/// 🧺️ Original-bound member read custody.
#[path = "📍️query-frame/🧺️member-read.rs"]
pub mod children_member_read;

/// 🧵️ Exact Store-bound child-row queries.
#[path = "📍️query-frame/🧬️scoped-row.rs"]
pub mod children_scoped_row;

/// 🧮️ Child-dependent publication frontier.
#[path = "📍️query-frame/🧮️frontier.rs"]
pub mod children_frontier;
