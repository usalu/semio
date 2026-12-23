//! 📌️ The origin of an intent on a mounted window.

use super::*;
#[test]
fn accepts_only_the_live_generation_and_nonzero_action(){
 use semio_framework::kernel::MountedUiActionOrigin;
 assert!(mounted_origin_matches(None,12));
 assert!(mounted_origin_matches(Some(MountedUiActionOrigin{activation_generation:12,action_sequence:7}),12));
 assert!(!mounted_origin_matches(Some(MountedUiActionOrigin{activation_generation:13,action_sequence:7}),12));
 assert!(!mounted_origin_matches(Some(MountedUiActionOrigin{activation_generation:12,action_sequence:0}),12));
}
