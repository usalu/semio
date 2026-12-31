//! 🗺️ Canvas overview layout, pointer drags and keyboard navigation.

use crate::rotation::{document_to_screen, screen_to_document, visible_bounds, RotatedCamera};

/// 👣️ Fraction of the visible screen covered by one plain or shifted arrow step.
pub const NAVIGATOR_KEY_STEP:f64=0.1;
/// 📄️ Fraction of the visible screen covered by a shifted arrow step.
pub const NAVIGATOR_KEY_PAGE:f64=0.5;

/// 📏️ The map projection of document points.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NavigatorLayout { pub scale:f64, pub left:f64, pub top:f64 }

impl NavigatorLayout {
    /// ➡️ Projects a document point to the map.
    pub fn to_map(&self,[x,y]:[f64;2])->[f64;2] { [self.left+x*self.scale,self.top+y*self.scale] }
}

/// ✊️ A drag keeps its starting map point, camera anchor and original scale.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NavigatorDrag { pub anchor:[f64;2], pub start:[f64;2], pub scale:f64 }

/// 🧩️ Fits both the drawing and visible document into the map.
pub fn navigator_layout(content:Option<[f64;4]>,camera:&RotatedCamera,viewport:[f64;2],map:[f64;2],padding:f64)->NavigatorLayout {
    let view=visible_bounds(*camera,viewport);
    let x=view.x.min(content.map_or(view.x,|box_|box_[0]));
    let y=view.y.min(content.map_or(view.y,|box_|box_[1]));
    let width=(view.x+view.width).max(content.map_or(view.x,|box_|box_[2]))-x;
    let height=(view.y+view.height).max(content.map_or(view.y,|box_|box_[3]))-y;
    let scale=((map[0]-2.0*padding)/width).min((map[1]-2.0*padding)/height);
    NavigatorLayout { scale,left:(map[0]-width*scale)/2.0-x*scale,top:(map[1]-height*scale)/2.0-y*scale }
}

/// 🔶️ Projects the four corners of the visible screen onto the map.
pub fn navigator_view(layout:&NavigatorLayout,camera:&RotatedCamera,viewport:[f64;2])->[[f64;2];4] {
    [[0.0,0.0],[viewport[0],0.0],viewport,[0.0,viewport[1]]].map(|point|layout.to_map(screen_to_document(*camera,viewport,point)))
}

/// 👇️ Grabs the existing view or centres it at an outside press.
pub fn navigator_press(layout:NavigatorLayout,camera:&RotatedCamera,viewport:[f64;2],point:[f64;2])->(RotatedCamera,NavigatorDrag) {
    let world=[(point[0]-layout.left)/layout.scale,(point[1]-layout.top)/layout.scale];
    let [x,y]=document_to_screen(*camera,viewport,world);
    let anchor=if x>=0.0 && x<=viewport[0] && y>=0.0 && y<=viewport[1] {[camera.x,camera.y]} else {world};
    (RotatedCamera {x:anchor[0],y:anchor[1],..*camera},NavigatorDrag {anchor,start:point,scale:layout.scale})
}

/// ✋️ Moves a grabbed view by the map displacement.
pub fn navigator_drag(drag:&NavigatorDrag,camera:&RotatedCamera,point:[f64;2])->RotatedCamera {
    RotatedCamera { x:drag.anchor[0]+(point[0]-drag.start[0])/drag.scale,y:drag.anchor[1]+(point[1]-drag.start[1])/drag.scale,..*camera }
}

/// ⌨️ Arrows pan in screen axes; Home centres existing content.
pub fn navigator_key(content:Option<[f64;4]>,camera:&RotatedCamera,viewport:[f64;2],key:&str,shift:bool)->Option<RotatedCamera> {
    if key=="Home" { return content.map(|[x0,y0,x1,y1]|RotatedCamera {x:(x0+x1)/2.0,y:(y0+y1)/2.0,..*camera}); }
    let (dx,dy)=match key {"ArrowLeft"=>(-1.0,0.0),"ArrowRight"=>(1.0,0.0),"ArrowUp"=>(0.0,-1.0),"ArrowDown"=>(0.0,1.0),_=>return None};
    let step=if shift {NAVIGATOR_KEY_PAGE} else {NAVIGATOR_KEY_STEP};
    let [x,y]=screen_to_document(*camera,viewport,[viewport[0]*(0.5+dx*step),viewport[1]*(0.5+dy*step)]);
    Some(RotatedCamera {x,y,..*camera})
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
