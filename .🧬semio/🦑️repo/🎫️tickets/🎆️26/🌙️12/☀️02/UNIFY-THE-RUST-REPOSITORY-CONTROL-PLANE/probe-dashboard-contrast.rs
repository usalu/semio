//! 🎨 Emits actual resolved dashboard theme colors for an independent oracle.
extern crate ui_styling;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/⌨️tui/🎨️theme/🦀️.rs"] mod theme;
use theme::{Theme,Surface,Role};
use ui_styling::appearance::AppearanceName;
fn main(){
 for (name,appearance) in [("dark",AppearanceName::Dark),("light",AppearanceName::Light)] {
  let t=Theme::new(appearance);
  for (n,r) in [("foreground",Role::Foreground),("muted",Role::MutedForeground),("accent",Role::Accent),("accentForeground",Role::AccentForeground),("activeForeground",Role::ActiveForeground),("success",Role::Success),("warning",Role::Warning),("danger",Role::Danger),("info",Role::Info)] {
   for (s,surface) in [("base",Surface::Base),("window",Surface::Window),("pane",Surface::Pane),("panel",Surface::Panel),("dialog",Surface::Dialog),("menu",Surface::Menu)] {let a=t.role(r);let b=t.surface(surface);println!("{name} {n} {s} {} {} {} {} {} {}",a[0],a[1],a[2],b[0],b[1],b[2]);}
  }
  for (n,r,b) in [("accent-pair",Role::AccentForeground,Role::Accent),("active-pair",Role::ActiveForeground,Role::ActiveBase),("hover-pair",Role::Foreground,Role::HoverInteractive)] {let a=t.role(r);let b=t.role(b);println!("{name} {n} role {} {} {} {} {} {}",a[0],a[1],a[2],b[0],b[1],b[2]);}
 }
}
